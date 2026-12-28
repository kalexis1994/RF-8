use crate::{
    envelope::Envelope, oscillator::OscillatorPair, parameters::*, resonant_filter::ResonantFilter,
};
// Recomputed on edits, outside the per-voice loop. Time knobs use exponential
// interpolation. Decay and release reach 1% of the initial error at time T.
pub struct VoiceCoefficients {
    envelopes: [[f32; 4]; 2],
    highpass_gain: f32,
    frequency_ratios: [f32; 2],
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
            frequency_ratios: [
                parameters[OSCILLATOR_ONE_OCTAVE].exp2(),
                ((parameters[OSCILLATOR_TWO_SEMITONES] + parameters[OSCILLATOR_TWO_CENTS] * 0.01)
                    / 12.)
                    .exp2(),
            ],
        }
    }
}

#[derive(Default, Clone, Copy)]
pub struct Voice {
    pub key: u8,
    pub gate: bool,
    pub active: bool,
    pub age: u64,
    frequency_hz: f32,
    oscillators: OscillatorPair,
    envelopes: [Envelope; 2],
    low_frequency: f32,
    filter: ResonantFilter,
}

impl Voice {
    pub fn start(key: u8, age: u64) -> Self {
        Self {
            key,
            active: true,
            gate: true,
            age,
            frequency_hz: 440. * ((key as f32 - 69.) / 12.).exp2(),
            oscillators: OscillatorPair::for_key(key),
            ..Self::default()
        }
    }
    pub fn render_sample(
        &mut self,
        parameters: &Parameters,
        coefficients: &VoiceCoefficients,
        sample_rate_hz: f32,
        lfo: f32,
        pitch_ratio: f32,
    ) -> f32 {
        let first_envelope = self.envelopes[0].advance(self.gate, &coefficients.envelopes[0]);
        let amplitude = self.envelopes[1].advance(self.gate, &coefficients.envelopes[1]);
        let contour = if parameters[FILTER_ENVELOPE_SOURCE] == 0. {
            first_envelope
        } else {
            amplitude
        };
        if !self.gate && amplitude < 0.00001 {
            self.active = false;
            return 0.;
        }
        let base_phase_step = self.frequency_hz * pitch_ratio / sample_rate_hz;
        let signal = self.oscillators.mix(
            parameters,
            coefficients.frequency_ratios,
            base_phase_step,
            lfo,
        );
        self.low_frequency += coefficients.highpass_gain * (signal - self.low_frequency);
        let cutoff_octaves = 9.5 * parameters[FILTER_CUTOFF]
            + 6. * contour * parameters[FILTER_ENVELOPE_DEPTH]
            + (self.key as f32 - 60.) * parameters[KEYBOARD_TRACKING] / 12.
            + lfo * parameters[FILTER_LFO_DEPTH] * 3.;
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
