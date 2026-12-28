//! JP-8 module board, selector voltages before the audio mix.
mod decimator;
mod integrator;
mod pitch;
mod tables {
    include!(concat!(env!("OUT_DIR"), "/oscillator_tables.rs"));
}
#[cfg(test)]
mod measurements;

use crate::parameters::*;
use decimator::Decimator;
use integrator::{Integrator, RESET_VOLTS, Tap};
pub use pitch::PitchPath;
use pitch::{MINIMUM_DUTY, PitchMemory, SUBSTEPS, charging_current, frequency_hz, key_voltage};

#[derive(Default, Clone, Copy)]
pub struct OscillatorPair {
    master: Integrator,
    slave: Integrator,
    pitch: [PitchMemory; 2],
    sine_feedback_volts: f64,
    decimator: Decimator,
}

#[derive(Clone, Copy)]
pub struct Modulation {
    pub lfo: f32,
    pub bend_octaves: f32,
    pub vibrato_octaves: f32,
    pub noise_volts: f32,
}

struct Controls {
    targets: [f64; 2],
    first_tap: Tap,
    second_tap: Tap,
    synchronized: bool,
    balance: f64,
}

impl Controls {
    fn read(
        parameters: &Parameters,
        path: &PitchPath,
        key: u8,
        envelope: f32,
        modulation: Modulation,
    ) -> Self {
        let movement = match parameters[PWM_SOURCE] as u8 {
            1 => 0.,
            2 => -envelope,
            _ => modulation.lfo,
        };
        let duty = (parameters[PULSE_WIDTH] as f64
            + movement as f64 * parameters[PULSE_WIDTH_MODULATION] as f64 * 0.5)
            .clamp(MINIMUM_DUTY, 1. - MINIMUM_DUTY);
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
            _ => Tap::Noise(modulation.noise_volts as f64),
        };
        let modulation_volts =
            (modulation.vibrato_octaves + 3. * envelope * parameters[PITCH_ENVELOPE_DEPTH]) as f64;
        let routing = parameters[PITCH_MODULATION_TARGET] as u8;
        let bend = modulation.bend_octaves as f64;
        let first = key_voltage(key, 12. * parameters[OSCILLATOR_ONE_OCTAVE] as f64) + bend;
        let range = parameters[OSCILLATOR_TWO_SEMITONES] as f64;
        let second = if parameters[OSCILLATOR_TWO_LOW_RANGE] > 0.5 {
            // Independent LOW tuning is exposed until its factory offset is measured.
            pitch::REFERENCE_VOLTS
                + (parameters[LOW_BASE_HZ] as f64 / path.reference_hz).log2()
                + range / 12.
        } else {
            key_voltage(key, range) + bend
        };
        Self {
            targets: [
                first + if routing == 2 { 0. } else { modulation_volts },
                second + path.fine_volts + if routing == 1 { 0. } else { modulation_volts },
            ],
            first_tap,
            second_tap,
            synchronized: parameters[OSCILLATOR_SYNC] > 0.5,
            balance: parameters[OSCILLATOR_MIX] as f64,
        }
    }
}

impl OscillatorPair {
    pub fn mix(
        &mut self,
        parameters: &Parameters,
        path: &PitchPath,
        key: u8,
        envelope: f32,
        modulation: Modulation,
    ) -> f32 {
        let controls = Controls::read(parameters, path, key, envelope, modulation);
        for _ in 0..SUBSTEPS {
            let signal = self.advance(&controls, path);
            self.decimator.push(signal as f32);
        }
        self.decimator.output()
    }

    fn advance(&mut self, controls: &Controls, path: &PitchPath) -> f64 {
        let slave_voltage = self.pitch[1].advance(controls.targets[1], path.settling_fraction);
        let slave_current = charging_current(frequency_hz(slave_voltage, path.reference_hz));
        let slave_sweep = self.slave.advance(slave_current, path.substep_seconds);

        // Predict the modulator without sync to break the feedback loop.
        // Correct its charge and audio area at the master's actual reset time.
        let predicted = slave_sweep.mean(controls.second_tap);
        let cross_volts = match controls.second_tap {
            Tap::SineJunction => predicted + 10. * self.sine_feedback_volts,
            _ => predicted,
        };
        let master_target = controls.targets[0] + path.cross_gain * cross_volts;
        let master_voltage = self.pitch[0].advance(master_target, path.settling_fraction);
        let master_current = charging_current(frequency_hz(master_voltage, path.reference_hz));
        let master_sweep = self.master.advance(master_current, path.substep_seconds);
        let first_volts = master_sweep.mean(controls.first_tap);
        let second_volts = if controls.synchronized {
            self.slave
                .synchronized_mean(slave_sweep, master_sweep, controls.second_tap)
        } else {
            predicted
        };

        // IC13A: non-inverting stage with 100k || 100pF over 10k.
        let junction = if matches!(controls.second_tap, Tap::SineJunction) {
            second_volts
        } else if controls.synchronized {
            let mut observer = self.slave;
            observer.synchronized_mean(slave_sweep, master_sweep, Tap::SineJunction)
        } else {
            slave_sweep.mean(Tap::SineJunction)
        };
        let prior = self.sine_feedback_volts;
        self.sine_feedback_volts += (junction - prior) * path.shaper_fraction;
        let second_audio = match controls.second_tap {
            Tap::SineJunction => junction + 5. * (prior + self.sine_feedback_volts),
            Tap::Noise(_) => second_volts,
            _ => second_volts - RESET_VOLTS * 0.5,
        };
        let first_audio = first_volts - RESET_VOLTS * 0.5;
        (first_audio + controls.balance * (second_audio - first_audio)) / 5.
    }
}

#[cfg(test)]
mod numerical_reference;
