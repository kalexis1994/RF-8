use crate::{
    envelope::Envelope,
    oscillator::{Modulation, OscillatorPair, PitchPath},
    parameters::*,
    resonant_filter::ResonantFilter,
};
// Recomputed on edits, outside the per-voice loop. Time knobs use exponential
// interpolation. Decay and release reach 1% of the initial error at time T.
pub struct VoiceCoefficients {
    pub(crate) thermal: crate::oscillator::thermal::ThermalCoefficients,
    pub noise: crate::controller_noise::NoiseCoefficients,
    envelopes: [[f32; 4]; 2],
    highpass_gain: f32,
    pitch_path: PitchPath,
}
impl VoiceCoefficients {
    pub fn new(parameters: &Parameters, sample_rate_hz: f32) -> Self {
        let rates = |[attack, decay, sustain, release]: [usize; 4]| {
            let tail =
                |duration: f32| (-4605.17 / (sample_rate_hz * 10000f32.powf(duration))).exp();
            [
                1. - (-1609.438 / (sample_rate_hz * 5000f32.powf(parameters[attack]))).exp(),
                1. - tail(parameters[decay]),
                parameters[sustain],
                tail(parameters[release]),
            ]
        };
        Self {
            thermal: crate::oscillator::thermal::ThermalCoefficients::new(
                parameters,
                1. / f64::from(sample_rate_hz),
            ),
            noise: crate::controller_noise::NoiseCoefficients::new(sample_rate_hz),
            envelopes: [
                rates([
                    ENVELOPE_ONE_ATTACK,
                    ENVELOPE_ONE_DECAY,
                    ENVELOPE_ONE_SUSTAIN,
                    ENVELOPE_ONE_RELEASE,
                ]),
                rates([
                    ENVELOPE_TWO_ATTACK,
                    ENVELOPE_TWO_DECAY,
                    ENVELOPE_TWO_SUSTAIN,
                    ENVELOPE_TWO_RELEASE,
                ]),
            ],
            highpass_gain: 1.
                - (-std::f32::consts::TAU * 15. * 200f32.powf(parameters[HIGHPASS_CUTOFF])
                    / sample_rate_hz)
                    .exp(),
            pitch_path: PitchPath::new(parameters, sample_rate_hz),
        }
    }
}

#[derive(Default, Clone, Copy)]
pub struct Voice {
    pub key: u8,
    pub gate: bool,
    pub active: bool,
    pub age: u64,
    pub(crate) oscillators: OscillatorPair,
    envelopes: [Envelope; 2],
    low_frequency: f32,
    filter: ResonantFilter,
}

impl Voice {
    pub fn start(&mut self, key: u8, age: u64) {
        *self = Self {
            key,
            active: true,
            gate: true,
            age,
            oscillators: self.oscillators,
            ..Self::default()
        };
    }
    pub fn render_sample(
        &mut self,
        parameters: &Parameters,
        coefficients: &VoiceCoefficients,
        sample_rate_hz: f32,
        modulation: Modulation,
    ) -> f32 {
        if !self.active {
            self.oscillators.mix(
                parameters,
                &coefficients.pitch_path,
                if self.age == 0 { 69 } else { self.key },
                0.,
                modulation,
            );
            return 0.;
        }
        let first_envelope = self.envelopes[0].advance(self.gate, &coefficients.envelopes[0]);
        let amplitude = self.envelopes[1].advance(self.gate, &coefficients.envelopes[1]);
        let contour = if parameters[FILTER_ENVELOPE_SOURCE] == 0. {
            first_envelope
        } else {
            amplitude
        };
        let signal = self.oscillators.mix(
            parameters,
            &coefficients.pitch_path,
            self.key,
            first_envelope,
            modulation,
        );
        if !self.gate && amplitude < 0.00001 {
            self.active = false;
            return 0.;
        }
        self.low_frequency += coefficients.highpass_gain * (signal - self.low_frequency);
        let cutoff_octaves = 9.5 * parameters[FILTER_CUTOFF]
            + 6. * contour * parameters[FILTER_ENVELOPE_DEPTH]
            + (self.key as f32 - 60.) * parameters[KEYBOARD_TRACKING] / 12.
            + modulation.lfo * parameters[FILTER_LFO_DEPTH] * 3.;
        let cutoff_hz = (24. * cutoff_octaves.exp2()).clamp(8., sample_rate_hz * 0.39);
        amplitude
            * self.filter.process(
                signal - self.low_frequency,
                cutoff_hz,
                sample_rate_hz,
                parameters,
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_time_and_reassignment_preserve_oscillator_motion() {
        let mut parameters = FACTORY_PROGRAMS[0].1;
        parameters[PITCH_ENVELOPE_DEPTH] = 0.;
        parameters[PULSE_WIDTH_MODULATION] = 0.;
        let coefficients = VoiceCoefficients::new(&parameters, 48000.);
        let modulation = Modulation {
            lfo: 0.,
            bend_octaves: 0.,
            vibrato_octaves: 0.,
            noise_volts: 0.,
        };
        let mut voice = Voice::default();
        let mut continuous = OscillatorPair::default();
        let step = |pair: &mut OscillatorPair| {
            pair.mix(&parameters, &coefficients.pitch_path, 69, 0., modulation)
        };
        for _ in 0..79 {
            assert_eq!(
                voice.render_sample(&parameters, &coefficients, 48000., modulation),
                0.
            );
            step(&mut continuous);
        }
        for age in 1..=2 {
            voice.start(69, age);
            for _ in 0..32 {
                assert_eq!(step(&mut voice.oscillators), step(&mut continuous));
            }
        }
    }
}
