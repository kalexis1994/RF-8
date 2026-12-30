//! JP-8 module board, selector voltages before the audio mix.
mod calibration;
pub use calibration::OscillatorCalibration;
mod coupled_step;
mod decimator;
mod flyback;
mod integrator;
mod pitch;
mod portamento;
mod selector;
pub(crate) use selector::SelectorSample;
pub(crate) mod thermal;
mod waveform_conversion;
mod tables {
    include!(concat!(env!("OUT_DIR"), "/oscillator_tables.rs"));
}
#[cfg(test)]
mod measurements;

use crate::parameters::*;
pub(crate) use decimator::Decimator;
use integrator::{Integrator, Tap};
pub use pitch::PitchPath;
pub(crate) use pitch::SUBSTEPS;
use pitch::{PitchMemory, charging_current, frequency_hz};

use crate::pulse_width::{MINIMUM_DUTY, PWM_SPAN};

// Sheet 12 R116/R126 mix LM-26 with +10 V before the width OTA.
// The effective AC/DC ratio is constrained by the Long 3 capture.
pub(crate) fn scanned_pwm_movement(shared: f32, depth: f32) -> f32 {
    const RETURN_GAIN: f32 = 0.89;
    -(PWM_SPAN as f32) * depth * (1. + RETURN_GAIN * shared).clamp(0., 2.)
}

#[derive(Default, Clone, Copy)]
pub struct OscillatorPair {
    pub calibration: [OscillatorCalibration; 2],
    pub(crate) drift: [thermal::PitchDrift; 2],
    pub(crate) held_pitch: Option<[f64; 2]>,
    glide: portamento::Glide,
    master: Integrator,
    slave: Integrator,
    pitch: [PitchMemory; 2],
    sine: waveform_conversion::SineStage,
    triangle: waveform_conversion::TriangleStage,
}

#[derive(Clone, Copy)]
pub struct Modulation {
    pub pulse_width_lfo: f32,
    pub bend_octaves: f32,
    pub common_pitch_octaves: f32,
    pub vibrato_octaves: f32,
    pub noise_volts: [f32; SUBSTEPS],
}

pub(crate) fn pulse_duty(parameters: &Parameters, envelope: f32, lfo: f32) -> f64 {
    let movement = match parameters[PWM_SOURCE] as u8 {
        1 => 0.,
        2 if parameters[CONTROL_PATH] != 0. => {
            -2. * PWM_SPAN as f32 * envelope * parameters[PULSE_WIDTH_MODULATION]
        }
        2 => -envelope * parameters[PULSE_WIDTH_MODULATION],
        _ => lfo,
    };
    // Keep the original Direct-mode limits for existing host automation.
    let minimum = if parameters[CONTROL_PATH] == 0. {
        MINIMUM_DUTY / 4.
    } else {
        MINIMUM_DUTY
    };

    (parameters[PULSE_WIDTH] as f64 + movement as f64 * 0.5).clamp(minimum, 1. - minimum)
}

struct Controls {
    targets: [f64; 2],
    first_tap: Tap,
    second_tap: Tap,
    synchronized: bool,
}

fn key_voltages(
    calibration: &[OscillatorCalibration; 2],
    parameters: &Parameters,
    key: u8,
) -> [f64; 2] {
    [
        calibration[0].key_voltage(key, 12. * f64::from(parameters[OSCILLATOR_ONE_OCTAVE])),
        calibration[1].key_voltage(
            if parameters[OSCILLATOR_TWO_LOW_RANGE] > 0.5 {
                36
            } else {
                key
            },
            f64::from(parameters[OSCILLATOR_TWO_SEMITONES]),
        ),
    ]
}

impl Controls {
    #[cfg(test)]
    fn read(
        calibration: &[OscillatorCalibration; 2],
        parameters: &Parameters,
        path: &PitchPath,
        key: u8,
        envelope: f32,
        modulation: Modulation,
    ) -> Self {
        Self::from_pitch(
            calibration,
            parameters,
            path,
            envelope,
            modulation,
            key_voltages(calibration, parameters, key),
        )
    }

    fn from_pitch(
        calibration: &[OscillatorCalibration; 2],
        parameters: &Parameters,
        path: &PitchPath,
        envelope: f32,
        modulation: Modulation,
        [first, second]: [f64; 2],
    ) -> Self {
        let duty = pulse_duty(parameters, envelope, modulation.pulse_width_lfo);
        let first_tap = match parameters[OSCILLATOR_ONE_WAVEFORM] as u8 {
            0 => Tap::Triangle,
            1 => Tap::Ramp,
            2 => Tap::Pulse(duty),
            _ => Tap::Pulse(0.5),
        };
        let second_tap = match parameters[OSCILLATOR_TWO_WAVEFORM] as u8 {
            0 => Tap::SineJunction,
            1 => Tap::Ramp,
            2 => Tap::Pulse(duty),
            _ => Tap::Noise(f64::from(modulation.noise_volts[0])),
        };
        let modulation_volts =
            (modulation.vibrato_octaves + 3. * envelope * parameters[PITCH_ENVELOPE_DEPTH]) as f64;
        let routing = parameters[PITCH_MODULATION_TARGET] as u8;
        let common_pitch = modulation.common_pitch_octaves as f64;
        let low = parameters[OSCILLATOR_TWO_LOW_RANGE] > 0.5;
        let first_cv = common_pitch
            + f64::from(modulation.bend_octaves * parameters[BEND_VCO_ONE])
            + if routing == 2 { 0. } else { modulation_volts };
        let second_cv = common_pitch
            + f64::from(modulation.bend_octaves * parameters[BEND_VCO_TWO])
            + path.fine_volts
            + if low { path.low_offset_volts } else { 0. }
            + if routing == 1 { 0. } else { modulation_volts };
        Self {
            targets: [
                first + calibration[0].modulation(first_cv),
                second + calibration[1].modulation(second_cv),
            ],
            first_tap,
            second_tap,
            synchronized: parameters[OSCILLATOR_SYNC] > 0.5,
        }
    }
}

impl OscillatorPair {
    // The free-running module capacitors have independent charge at power-on.
    // Fixed, irregular fractions keep renders repeatable without the comb nulls
    // that eight equally spaced copies of a unison note would produce.
    pub(crate) fn power_on(&mut self, module: usize) {
        const CHARGE_FRACTIONS: [[f64; 2]; 8] = [
            [0.07, 0.42],
            [0.67, 0.14],
            [0.29, 0.86],
            [0.91, 0.53],
            [0.22, 0.33],
            [0.48, 0.79],
            [0.81, 0.17],
            [0.11, 0.64],
        ];
        let [first, second] = CHARGE_FRACTIONS[module];
        self.master.set_initial_charge(first);
        self.slave.set_initial_charge(second);
    }

    pub(crate) fn initialize_glide(&mut self) {
        self.glide = Default::default();
    }

    pub fn selector_samples(
        &mut self,
        parameters: &Parameters,
        path: &PitchPath,
        key: u8,
        envelope: f32,
        modulation: Modulation,
    ) -> [SelectorSample; SUBSTEPS] {
        let target = self
            .held_pitch
            .unwrap_or_else(|| key_voltages(&self.calibration, parameters, key));
        let mut controls = Controls::from_pitch(
            &self.calibration,
            parameters,
            path,
            envelope,
            modulation,
            self.glide.advance(target, path.portamento),
        );
        std::array::from_fn(|index| {
            if let Tap::Noise(volts) = &mut controls.second_tap {
                *volts = f64::from(modulation.noise_volts[index]);
            }
            self.advance(&controls, path)
        })
    }
}

#[cfg(test)]
mod chord_tests;
#[cfg(test)]
mod controller_checks;
#[cfg(test)]
mod coupled_reference;
#[cfg(test)]
mod flyback_tests;
#[cfg(test)]
mod numerical_reference;
