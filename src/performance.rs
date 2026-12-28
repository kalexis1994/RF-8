use crate::{
    arpeggiator::{Arpeggiator, Gate},
    module_controller::{Board, PitchScanner},
    parameters::*,
    voice::Voice,
};

#[derive(Default)]
pub struct Performance {
    pub voices: [Voice; 8],
    thermal: crate::oscillator::thermal::ThermalBank,
    panel: [crate::filter::Panel; 2],
    pitch: PitchScanner,
    mixers: [crate::mixer::Controller; 2],
    envelopes: [crate::envelope::Controller; 2],
    pub amplifier: [crate::amplifier::Controller; 2],
    arpeggiator: Arpeggiator,
    pub lfo: crate::lfo::Controller,
    pub noise_sources: [crate::controller_noise::ControllerNoise; 2],
    output: crate::output_stage::Board,
    sustain_pedal: bool,
    voice_sequence: u64,
    midi_bender_position: f32,
    modulation_wheel: f32,
}
impl Performance {
    pub fn set_pitch_scan(&mut self, profile: crate::ScanCalibration) {
        self.pitch = PitchScanner::new(profile);
        for voice in &mut self.voices {
            voice.oscillators.held_pitch = None;
        }
    }

    pub fn reset(&mut self) {
        let lfo_calibration = self.lfo.calibration;
        let mixers = self.voices.each_ref().map(|voice| voice.mixer.calibration);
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
            pitch: self.pitch.restart(),
            noise_sources: self
                .noise_sources
                .each_ref()
                .map(|source| source.reset_signal()),
            amplifier: self
                .amplifier
                .each_ref()
                .map(|controller| controller.reset_signal()),
            ..Self::default()
        };
        self.lfo.calibration = lfo_calibration;
        for (voice, profile) in self.voices.iter_mut().zip(mixers) {
            voice.mixer.calibration = profile;
        }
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
        if !self.voices.iter().any(|voice| voice.gate) {
            self.lfo.trigger_delay();
        }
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
                80 => self.lfo.pad_pressed = value >= 64,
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
                self.midi_bender_position =
                    ((value as u16 * 128 + key as u16) as f32 - 8192.) / 8192.
            }
            _ => {}
        }
    }
    pub fn sample(&mut self, boards: &[Board; 2], sample_rate_hz: f32) -> f32 {
        let parameters = &boards[0].settings;
        let coefficients = &boards[0].rates;
        if parameters[ARPEGGIATOR_ENABLED] > 0.5 && parameters[ARP_CLOCK] == 2. {
            let gate = self
                .arpeggiator
                .advance_internal(parameters, sample_rate_hz);
            self.apply_gate(gate);
        }
        let [upper_early, lower_early] = crate::mixer::early_noise_boards(parameters);
        self.pitch
            .advance(&mut self.voices, parameters, sample_rate_hz);
        let low = parameters[OSCILLATOR_TWO_LOW_RANGE] > 0.5;
        let noise = [
            self.noise_sources[0].sample(&coefficients.noise, upper_early, low, 0),
            self.noise_sources[1].sample(&coefficients.noise, lower_early, low, 1),
        ];
        let modulation_frame = self.lfo.advance_with_noise(
            parameters,
            &coefficients.lfo,
            &noise[0].sample_hold,
            self.modulation_wheel,
        );
        let bend = (self.midi_bender_position + parameters[BENDER_POSITION]).clamp(-1., 1.);
        // Approximate full-scale lever travel as one volt at the filter summing node.
        let filter_bend = bend * parameters[BEND_VCF_DEPTH] * parameters[BEND_VCF];
        let groups: [_; 2] = std::array::from_fn(|i| {
            let board = &boards[i];
            let settings = &board.settings;
            let rates = &board.rates;
            let filter = self.panel[i]
                .advance(settings, &rates.filter, modulation_frame.filter)
                .with_performance_voltage(
                    modulation_frame.pad.filter_volts * f64::from(settings[PAD_VCF_ENABLED])
                        + f64::from(filter_bend),
                );
            let frame = crate::voice::ControllerFrame {
                mixer: rates.mixer.advance_board(&mut self.mixers[i], i),
                amplifier: self.amplifier[i].advance(
                    settings,
                    rates.amplifier_control,
                    modulation_frame.shared,
                ),
                envelopes: self.envelopes[i].advance(&rates.envelopes),
            };
            (filter, frame)
        });
        let drift = self.thermal.advance(&coefficients.thermal);
        let mut buses = [[0.; crate::oscillator::SUBSTEPS]; 2];
        for (index, voice) in self.voices.iter_mut().enumerate() {
            voice.oscillators.drift = drift[index];
            let group = index / 4;
            let board = &boards[group];
            let settings = &board.settings;
            let (filter, frame) = groups[group];
            let (pulse_width_lfo, vibrato_octaves) = if settings[CONTROL_PATH] != 0. {
                (
                    crate::oscillator::scanned_pwm_movement(
                        modulation_frame.shared,
                        settings[PULSE_WIDTH_MODULATION],
                    ),
                    modulation_frame.filter * (settings[VIBRATO_DEPTH] + self.modulation_wheel)
                        / 12.,
                )
            } else {
                (
                    modulation_frame.pulse_width,
                    modulation_frame.vibrato_octaves,
                )
            };
            let modulation = crate::oscillator::Modulation {
                pulse_width_lfo,
                bend_octaves: bend * settings[BEND_VCO_DEPTH] / 12.,
                common_pitch_octaves: modulation_frame.pad.pitch_octaves
                    * settings[PAD_VCO_ENABLED],
                vibrato_octaves,
                noise_volts: noise[index / 4].audio_volts,
            };
            let contribution = voice.bus_contribution_volts(
                settings,
                &board.rates,
                filter.for_voice(index, &voice.filter.calibration),
                frame,
                modulation,
            );
            for (bus, volts) in buses[index / 4].iter_mut().zip(contribution) {
                *bus += volts;
            }
        }
        self.output.render(buses, &coefficients.output)
    }
}
