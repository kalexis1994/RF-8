use crate::{
    arpeggiator::{Arpeggiator, Gate},
    parameters::*,
    voice::{Voice, VoiceCoefficients},
};

#[derive(Default)]
pub struct Performance {
    pub voices: [Voice; 8],
    thermal: crate::oscillator::thermal::ThermalBank,
    panel: crate::filter::Panel,
    envelopes: [crate::envelope::Controller; 2],
    pub amplifier: [crate::amplifier::Controller; 2],
    arpeggiator: Arpeggiator,
    random_state: u32,
    noise_sources: [crate::controller_noise::ControllerNoise; 2],
    sample_and_hold: f32,
    sustain_pedal: bool,
    voice_sequence: u64,
    lfo_phase: f32,
    pitch_bend_semitones: f32,
    modulation_wheel: f32,
}
fn vibrato_octaves(panel_semitones: f32, wheel: f32, waveform: f32) -> f32 {
    (panel_semitones + wheel) * waveform / 12.
}

impl Performance {
    pub fn reset(&mut self) {
        let envelope_profiles = self
            .voices
            .each_ref()
            .map(|voice| voice.envelopes.map(|chip| chip.calibration));
        let amplifiers = self
            .voices
            .each_ref()
            .map(|voice| voice.amplifier.calibration);
        let filters = self.voices.each_ref().map(|voice| voice.filter.calibration);
        let calibration = self
            .voices
            .each_ref()
            .map(|voice| voice.oscillators.calibration);
        *self = Self {
            thermal: self.thermal,
            amplifier: self
                .amplifier
                .each_ref()
                .map(|controller| controller.reset_signal()),
            ..Self::default()
        };
        self.set_calibration(calibration);
        self.set_envelope_calibration(envelope_profiles);
        for ((voice, filter), amplifier) in self.voices.iter_mut().zip(filters).zip(amplifiers) {
            voice.filter.calibration = filter;
            voice.amplifier.calibration = amplifier;
        }
    }

    pub fn set_calibration(&mut self, calibration: [[crate::OscillatorCalibration; 2]; 8]) {
        for (voice, pair) in self.voices.iter_mut().zip(calibration) {
            voice.oscillators.calibration = pair;
        }
    }

    pub fn set_envelope_calibration(&mut self, profiles: [[crate::EnvelopeCalibration; 2]; 8]) {
        for (voice, pair) in self.voices.iter_mut().zip(profiles) {
            for (chip, profile) in voice.envelopes.iter_mut().zip(pair) {
                chip.install(profile);
            }
        }
    }

    fn play(&mut self, key: u8) {
        self.voice_sequence += 1;
        let voice = self
            .voices
            .iter_mut()
            .min_by_key(|voice| (voice.active, voice.gate, voice.age))
            .unwrap();
        voice.start(key, self.voice_sequence);
    }
    fn release(&mut self) {
        for voice in &mut self.voices {
            voice.gate = false;
        }
    }
    fn draw_random(&mut self) -> u32 {
        self.random_state = self
            .random_state
            .wrapping_mul(1664525)
            .wrapping_add(1013904223);
        self.random_state
    }
    fn apply_gate(&mut self, gate: Gate) {
        match gate {
            Gate::Hold => {}
            Gate::Close => self.release(),
            Gate::Open(key) => {
                self.release();
                self.play(key);
            }
        }
    }
    pub fn handle_midi(&mut self, data: [u8; 3], length: u8, parameters: &Parameters) {
        let [status, key, value] = data;
        let arpeggiator_enabled = parameters[ARPEGGIATOR_ENABLED] > 0.5;
        if arpeggiator_enabled && parameters[ARP_CLOCK] == 0. && length == 1 {
            let gate = self.arpeggiator.transport(status, parameters);
            self.apply_gate(gate);
            return;
        }
        if length != 3 || key >= 128 || value >= 128 {
            return;
        }
        match status & 0xf0 {
            0x90 if value > 0 => {
                self.arpeggiator.press(key);
                if !arpeggiator_enabled {
                    for voice in &mut self.voices {
                        if voice.key == key {
                            voice.gate = false;
                        }
                    }
                    self.play(key);
                }
            }
            0x80 | 0x90 => {
                self.arpeggiator.release(key);
                if arpeggiator_enabled && self.arpeggiator.is_empty() {
                    self.release();
                }
                if !arpeggiator_enabled && !self.sustain_pedal {
                    for voice in &mut self.voices {
                        if voice.key == key {
                            voice.gate = false;
                        }
                    }
                }
            }
            0xb0 => match key {
                1 => self.modulation_wheel = value as f32 / 127.,
                64 => {
                    self.sustain_pedal = value >= 64;
                    if !self.sustain_pedal && !arpeggiator_enabled {
                        for voice in &mut self.voices {
                            if !self.arpeggiator.contains(voice.key) {
                                voice.gate = false;
                            }
                        }
                    }
                }
                119 if arpeggiator_enabled && parameters[ARP_CLOCK] == 1. => {
                    let gate = self.arpeggiator.external_gate(value >= 64, parameters);
                    self.apply_gate(gate)
                }
                120 => self.reset(),
                123 => {
                    self.arpeggiator.clear_keys();
                    self.release();
                }
                _ => {}
            },
            0xe0 => {
                self.pitch_bend_semitones =
                    ((value as u16 * 128 + key as u16) as f32 - 8192.) / 4096.
            }
            _ => {}
        }
    }
    pub fn sample(
        &mut self,
        parameters: &Parameters,
        coefficients: &VoiceCoefficients,
        sample_rate_hz: f32,
    ) -> f32 {
        if parameters[ARPEGGIATOR_ENABLED] > 0.5 && parameters[ARP_CLOCK] == 2. {
            let gate = self
                .arpeggiator
                .advance_internal(parameters, sample_rate_hz);
            self.apply_gate(gate);
        }
        let modulator = match parameters[LFO_SHAPE] as u8 {
            1 => 1. - 2. * self.lfo_phase,
            2 => {
                if self.lfo_phase < 0.5 {
                    1.
                } else {
                    -1.
                }
            }
            3 => self.sample_and_hold,
            _ => (self.lfo_phase * std::f32::consts::TAU).sin(),
        };
        if self.lfo_phase + parameters[LFO_RATE_HZ] / sample_rate_hz >= 1.
            && parameters[LFO_SHAPE] == 3.
        {
            self.sample_and_hold = self.draw_random() as i32 as f32 / 2147483648.;
        }
        self.lfo_phase = (self.lfo_phase + parameters[LFO_RATE_HZ] / sample_rate_hz).fract();
        let vibrato_octaves =
            vibrato_octaves(parameters[VIBRATO_DEPTH], self.modulation_wheel, modulator);
        let mut noise_volts = [0.; 2];
        for (group, source) in self.noise_sources.iter_mut().enumerate() {
            noise_volts[group] = source.sample(
                &coefficients.noise,
                parameters[OSCILLATOR_TWO_LOW_RANGE] > 0.5,
                group,
            );
        }
        let filter = self
            .panel
            .advance(parameters, &coefficients.filter, modulator);
        let shapes = self
            .envelopes
            .each_mut()
            .map(|controller| controller.advance(&coefficients.envelopes));
        let levels = self.amplifier.each_mut().map(|controller| {
            controller.advance(parameters, coefficients.amplifier_control, modulator)
        });
        let drift = self.thermal.advance(&coefficients.thermal);
        let mut sum = 0.;
        for (index, voice) in self.voices.iter_mut().enumerate() {
            voice.oscillators.drift = drift[index];
            let modulation = crate::oscillator::Modulation {
                lfo: modulator,
                bend_octaves: self.pitch_bend_semitones / 12.,
                vibrato_octaves,
                noise_volts: noise_volts[index / 4],
            };
            sum += voice.render_sample(
                parameters,
                coefficients,
                filter.for_voice(index, &voice.filter.calibration),
                levels[index / 4],
                shapes[index / 4],
                modulation,
            );
        }
        let mixed_signal = sum * parameters[OUTPUT_LEVEL] * 0.32;
        mixed_signal / (1. + mixed_signal * mixed_signal).sqrt()
    }
}

#[test]
fn full_vibrato_spans_two_octaves_with_the_wheel_down() {
    let depth = MAXIMUM[VIBRATO_DEPTH];
    assert_eq!(vibrato_octaves(depth, 0., 1.), 1.);
    assert_eq!(vibrato_octaves(depth, 0., -1.), -1.);
    assert_eq!(vibrato_octaves(1., 0., 1.), 1. / 12.);
}
