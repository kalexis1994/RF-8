use crate::{
    amplifier::{Amplifier, ControllerRates, Level, OutputRates},
    envelope::Envelope,
    filter::{FilterCoefficients, FilterFrame, VoiceFilter},
    oscillator::{Modulation, OscillatorPair, PitchPath},
    parameters::*,
};
// Recomputed on edits, outside the per-voice loop.
pub struct VoiceCoefficients {
    pub(crate) thermal: crate::oscillator::thermal::ThermalCoefficients,
    pub lfo: crate::lfo::Rates,
    pub noise: crate::controller_noise::NoiseCoefficients,
    pub output: crate::output_stage::Circuit,
    pub mixer: crate::mixer::Coefficients,
    pub envelopes: crate::envelope::ControllerRates,
    pub filter: FilterCoefficients,
    pub amplifier_control: ControllerRates,
    output_rates: OutputRates,
    pub(crate) pitch_path: PitchPath,
}
impl VoiceCoefficients {
    pub fn new(
        parameters: &Parameters,
        sample_rate_hz: f32,
        timing: &[crate::EnvelopeTiming; 2],
    ) -> Self {
        Self {
            thermal: crate::oscillator::thermal::ThermalCoefficients::new(
                parameters,
                1. / f64::from(sample_rate_hz),
            ),
            lfo: crate::lfo::Rates::new(parameters, sample_rate_hz),
            output: crate::output_stage::Circuit::new(parameters, sample_rate_hz),
            mixer: crate::mixer::Coefficients::new(parameters, sample_rate_hz),
            noise: crate::controller_noise::NoiseCoefficients::new(sample_rate_hz)
                .with_mixer_load(parameters[OSCILLATOR_TWO_WAVEFORM] == 3.),
            envelopes: crate::envelope::ControllerRates::new(parameters, sample_rate_hz, timing),
            filter: FilterCoefficients::new(sample_rate_hz),
            amplifier_control: ControllerRates::new(1. / f64::from(sample_rate_hz)),
            output_rates: OutputRates::new(
                1. / (f64::from(sample_rate_hz) * crate::oscillator::SUBSTEPS as f64),
            ),
            pitch_path: PitchPath::new(parameters, sample_rate_hz),
        }
    }
}

#[derive(Default, Clone, Copy)]
pub struct Voice {
    pub key: u8,
    pub gate: bool,
    pub active: bool,
    damped: bool,
    bias_initialized: bool,
    pub age: u64,
    pub(crate) oscillators: OscillatorPair,
    pub(crate) mixer: crate::mixer::SourceMixer,
    pub(crate) envelopes: [Envelope; 2],
    pub(crate) filter: VoiceFilter,
    pub(crate) amplifier: Amplifier,
}

#[derive(Clone, Copy)]
pub(crate) struct ControllerFrame {
    pub mixer: crate::mixer::Levels,
    pub amplifier: Level,
    pub envelopes: [crate::envelope::Shape; 2],
}

impl Voice {
    pub fn release(&mut self, damp: bool) {
        self.gate = false;
        self.damped |= damp;
    }
    pub fn retune_legato(&mut self, key: u8) {
        self.key = key;
        for chip in &mut self.envelopes {
            chip.track_key(key);
        }
    }

    pub fn start(&mut self, key: u8, age: u64) {
        if self.age == 0 {
            self.oscillators.initialize_glide();
        }
        self.key = key;
        self.active = true;
        self.gate = true;
        self.damped = false;
        self.age = age;
        for chip in &mut self.envelopes {
            chip.trigger(key);
        }
    }
    pub fn bus_contribution_volts(
        &mut self,
        parameters: &Parameters,
        coefficients: &VoiceCoefficients,
        filter_frame: FilterFrame,
        mut frame: ControllerFrame,
        modulation: Modulation,
    ) -> [f64; crate::oscillator::SUBSTEPS] {
        let key = if self.age == 0 { 69 } else { self.key };
        if self.damped {
            for shape in &mut frame.envelopes {
                shape.release_exponent = shape.minimum_time_release_exponent;
            }
        }
        if !self.bias_initialized {
            let mean = self.mixer.initialize_bias(
                frame.mixer,
                &coefficients.mixer,
                parameters,
                modulation.pulse_width_lfo,
            );
            self.filter.initialize_bias(mean, filter_frame);
            self.bias_initialized = true;
        }
        let first_envelope = self.envelopes[0].advance(self.gate, frame.envelopes[0]);
        let amplitude = self.envelopes[1].advance(self.gate, frame.envelopes[1]);
        let contour = if parameters[FILTER_ENVELOPE_SOURCE] == 0. {
            first_envelope
        } else {
            amplitude
        };
        let sources = self.oscillators.selector_samples(
            parameters,
            &coefficients.pitch_path,
            key,
            first_envelope,
            modulation,
        );
        let signal = self
            .mixer
            .tp4_volts(sources, frame.mixer, &coefficients.mixer)
            .map(|volts| volts / crate::filter::TP4_PEAK_VOLTS);
        let cutoff_hz = filter_frame.cutoff_hz(key, contour);
        let filtered =
            self.filter
                .process(signal, coefficients.filter.circuit, filter_frame, cutoff_hz);
        let contribution = self.amplifier.process(
            filtered,
            amplitude,
            frame.amplifier,
            coefficients.output_rates,
        );
        if !self.gate && amplitude < 0.00001 {
            // Leave any IC29/IC1 decay on the bus after the voice becomes free.
            self.active = false;
        }
        contribution
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_time_and_reassignment_preserve_oscillator_motion() {
        let mut parameters = PANEL_DEFAULTS;
        parameters[PITCH_ENVELOPE_DEPTH] = 0.;
        parameters[PULSE_WIDTH_MODULATION] = 0.;
        let coefficients = VoiceCoefficients::new(&parameters, 48000., &Default::default());
        let modulation = Modulation {
            pulse_width_lfo: 0.,
            bend_octaves: 0.,
            common_pitch_octaves: 0.,
            vibrato_octaves: 0.,
            noise_volts: [0.; crate::oscillator::SUBSTEPS],
        };
        let frame = crate::filter::Panel::default().advance(&parameters, &coefficients.filter, 0.);
        let mut voice = Voice::default();
        let mut continuous = OscillatorPair::default();
        let step = |pair: &mut OscillatorPair| {
            pair.selector_samples(&parameters, &coefficients.pitch_path, 69, 0., modulation)
                .map(|sample| sample.volts)
        };
        for _ in 0..79 {
            assert_eq!(
                voice.bus_contribution_volts(
                    &parameters,
                    &coefficients,
                    frame,
                    ControllerFrame {
                        mixer: coefficients.mixer.advance(&mut Default::default())[0],
                        amplifier: Level::default(),
                        envelopes: crate::envelope::Controller::default()
                            .advance(&coefficients.envelopes),
                    },
                    modulation
                ),
                [0.; crate::oscillator::SUBSTEPS]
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
