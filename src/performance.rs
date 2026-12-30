mod midi;
use crate::{
    arpeggiator::Arpeggiator,
    module_controller::{Board, PitchScanner},
    parameters::*,
    voice::Voice,
};

#[derive(Default)]
pub struct Performance {
    pub voices: [Voice; 8],
    pub(crate) computune: crate::computune::Computune,
    mute_seconds: f64,
    warm_up_enabled: bool,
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
    keyboard: crate::keyboard::Keyboard,
    pub lower_lfo: crate::lfo::Controller,
    midi_bender_position: f32,
    modulation_wheel: f32,
}
impl Performance {
    pub(crate) fn power_on() -> Self {
        let mut engine = Self::default();
        for (module, voice) in engine.voices.iter_mut().enumerate() {
            voice.oscillators.power_on(module);
        }
        engine
    }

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
            computune: self.computune,
            mute_seconds: self.mute_seconds,
            warm_up_enabled: self.warm_up_enabled,
            pitch: self.pitch.restart(),
            noise_sources: self
                .noise_sources
                .each_ref()
                .map(|source| source.reset_signal()),
            amplifier: self
                .amplifier
                .each_ref()
                .map(|controller| controller.reset_signal()),
            ..Self::power_on()
        };
        self.lfo.calibration = lfo_calibration;
        self.lower_lfo.calibration = lfo_calibration;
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

    pub fn sample(&mut self, boards: &[Board; 2], sample_rate_hz: f32) -> [f32; 2] {
        let parameters = &boards[0].settings;
        let coefficients = &boards[0].rates;
        let warm_up = parameters[THERMAL_RISE_CELSIUS] > 0.;
        if self.warm_up_enabled && !warm_up {
            // Bypassing the simulated temperature also removes its stored correction.
            for voice in &mut self.voices {
                voice.oscillators.calibration = voice
                    .oscillators
                    .calibration
                    .map(|trim| trim.reference_trim());
            }
        }
        self.warm_up_enabled = warm_up;
        let drift = self.thermal.advance(&coefficients.thermal);
        let tuning = self.computune.manual();
        self.computune
            .advance(&mut self.voices, &drift, sample_rate_hz);
        const FADE_SECONDS: f64 = 0.004;
        if tuning {
            if self.mute_seconds >= FADE_SECONDS {
                return [0.; 2];
            }
            self.mute_seconds += 1. / f64::from(sample_rate_hz);
            if self.mute_seconds >= FADE_SECONDS {
                // Clear gates, held keys, arpeggio and stale KCV holds at silence.
                self.reset();
                return [0.; 2];
            }
        } else {
            self.mute_seconds = 0.;
        }
        if parameters[ARPEGGIATOR_ENABLED] > 0.5 && parameters[ARP_CLOCK] == 2. {
            let gate = self
                .arpeggiator
                .advance_internal(parameters, sample_rate_hz);
            self.apply_gate(gate, parameters);
        }
        let [upper_early, lower_early] = crate::mixer::early_noise_boards(parameters);
        self.pitch.advance_parts(
            &mut self.voices,
            [parameters, &boards[1].settings],
            sample_rate_hz,
        );
        let low = parameters[OSCILLATOR_TWO_LOW_RANGE] > 0.5;
        let noise = [
            self.noise_sources[0].sample(&coefficients.noise, upper_early, low, 0),
            self.noise_sources[1].sample(
                &boards[1].rates.noise,
                lower_early,
                boards[1].settings[OSCILLATOR_TWO_LOW_RANGE] > 0.5,
                1,
            ),
        ];
        let upper_frame = self.lfo.advance_with_noise(
            parameters,
            &coefficients.lfo,
            &noise[0].sample_hold,
            self.modulation_wheel,
        );
        let lower_frame = (parameters[KEY_MODE] != 0.).then(|| {
            self.lower_lfo.advance_with_noise(
                &boards[1].settings,
                &boards[1].rates.lfo,
                &noise[1].sample_hold,
                self.modulation_wheel,
            )
        });
        let modulation_frames = [&upper_frame, lower_frame.as_ref().unwrap_or(&upper_frame)];
        let bend = (self.midi_bender_position + parameters[BENDER_POSITION]).clamp(-1., 1.);
        // Approximate full-scale lever travel as one volt at the filter summing node.
        let filter_bend = bend * parameters[BEND_VCF_DEPTH] * parameters[BEND_VCF];
        let groups: [_; 2] = std::array::from_fn(|i| {
            let modulation_frame = modulation_frames[i];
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
        let mut buses = [[0.; crate::oscillator::SUBSTEPS]; 2];
        for (index, voice) in self.voices.iter_mut().enumerate() {
            voice.oscillators.drift = drift[index];
            let group = index / 4;
            let modulation_frame = modulation_frames[group];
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
        let stereo = self.output.render_stereo(buses, &coefficients.output);
        if tuning {
            stereo.map(|sample| sample * (1. - self.mute_seconds / FADE_SECONDS) as f32)
        } else {
            stereo
        }
    }
}
