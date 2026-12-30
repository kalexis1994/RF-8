//! Portable RackForge adapter. Audio processing lives in the synthesis modules.
mod amplifier;
mod arpeggiator;
mod assignment;
mod bipolar;
mod computune;
mod controller_noise;
mod envelope;
mod filter;
mod held_keys;
mod keyboard;
mod lfo;
mod mixer;
mod module_controller;
pub use module_controller::ScanCalibration;
mod oscillator;
mod output_stage;
mod parameters;
mod patch_state;
mod performance;
mod program_editor;
mod program_memory;
mod rc_feedback;
mod stereo_width;
mod voice;
mod white_noise;
pub use amplifier::{AmplifierCalibration, AmplifierControllerCalibration};
pub use controller_noise::NoiseCalibration;
pub use envelope::{EnvelopeCalibration, EnvelopeTiming};
pub use filter::FilterCalibration;
pub use lfo::LfoCalibration;
pub use mixer::MixerCalibration;
use module_controller::Board;
pub use oscillator::OscillatorCalibration;
mod pulse_width;
use parameters::*;
use performance::Performance;
pub use pulse_width::PWM_SPAN;
use rackforge_plugin_sdk::{MidiEvent, ParameterEvent, Processor, export_processor};
#[cfg(test)]
mod processor_tests;
pub struct Rf8Processor {
    sample_rate_hz: f32,
    parameters: Parameters,
    lower: Parameters,
    envelope_timing: [EnvelopeTiming; 2],
    controllers: [Board; 2],
    performance: Performance,
    stereo: stereo_width::StereoWidth,
    programs: program_memory::Library,
}
impl Default for Rf8Processor {
    fn default() -> Self {
        let parameters = FACTORY_PROGRAMS[0].1;
        let envelope_timing = Default::default();
        Self {
            sample_rate_hz: 48000.,
            parameters,
            lower: parameters,
            envelope_timing,
            controllers: std::array::from_fn(|_| {
                Board::new(
                    &parameters,
                    48000.,
                    &envelope_timing,
                    ScanCalibration::module(),
                )
            }),
            performance: Performance::power_on(),
            stereo: stereo_width::StereoWidth::new(48000.),
            programs: Default::default(),
        }
    }
}
impl Rf8Processor {
    /// Install VR13, VR15 and effective OTA offsets for voices A through H.
    pub fn set_mixer_calibration(&mut self, profiles: [MixerCalibration; 8]) {
        for (voice, profile) in self.performance.voices.iter_mut().zip(profiles) {
            voice.mixer.calibration = profile;
        }
    }

    /// Install independent noise profiles for A–D and E–H without resetting C90.
    pub fn set_noise_calibration(&mut self, profiles: [NoiseCalibration; 2]) {
        for (source, profile) in self.performance.noise_sources.iter_mut().zip(profiles) {
            source.calibration = profile;
        }
    }

    /// Calibrate the selected Whole-mode controller without restarting the oscillator.
    pub fn set_lfo_calibration(&mut self, profile: LfoCalibration) {
        self.performance.lfo.calibration = profile;
        self.performance.lower_lfo.calibration = profile;
    }

    fn refresh_coefficients(&mut self) {
        self.lower = lower_settings(&self.parameters);
        for (board, settings) in self
            .controllers
            .iter_mut()
            .zip([&self.parameters, &self.lower])
        {
            board.edit(settings, self.sample_rate_hz, &self.envelope_timing);
        }
    }

    /// Install measured A–D, E–H and interface timings. Seed the holds on the next render.
    pub fn set_scan_calibration(&mut self, modules: [ScanCalibration; 2], pitch: ScanCalibration) {
        self.controllers = std::array::from_fn(|i| {
            Board::new(
                [&self.parameters, &self.lower][i],
                self.sample_rate_hz,
                &self.envelope_timing,
                modules[i],
            )
        });
        self.performance.set_pitch_scan(pitch);
    }

    /// Set the shared panel law for ENV-1 and ENV-2 without interrupting notes.
    pub fn set_envelope_timing(&mut self, timing: [EnvelopeTiming; 2]) {
        self.envelope_timing = timing;
        self.refresh_coefficients();
    }

    /// Set independent IR3R01 profiles in voice order A..H, ENV-1 then ENV-2.
    pub fn set_envelope_calibration(&mut self, profiles: [[EnvelopeCalibration; 2]; 8]) {
        self.performance.set_envelope_calibration(profiles);
    }

    /// Install separate LM-39 calibrations for the A–D and E–H controllers.
    pub fn set_amplifier_controllers(&mut self, profiles: [AmplifierControllerCalibration; 2]) {
        for (controller, profile) in self.performance.amplifier.iter_mut().zip(profiles) {
            controller.calibration = profile;
        }
    }

    /// Set VR17, VR18 and IC28 matching for physical voices A through H.
    pub fn set_amplifier_calibration(&mut self, profiles: [AmplifierCalibration; 8]) {
        for (voice, profile) in self.performance.voices.iter_mut().zip(profiles) {
            voice.amplifier.calibration = profile;
        }
    }

    /// Set eight independent filter profiles in physical voice order A..H.
    pub fn set_filter_calibration(&mut self, profiles: [FilterCalibration; 8]) {
        for (voice, profile) in self.performance.voices.iter_mut().zip(profiles) {
            voice.filter.calibration = profile;
        }
    }

    /// Set board calibration in A..H order, VCO-1 then VCO-2.
    /// This belongs to the instrument and survives patch and transport resets.
    pub fn set_oscillator_calibration(&mut self, calibration: [[OscillatorCalibration; 2]; 8]) {
        self.performance.set_calibration(calibration);
    }
}
impl Processor for Rf8Processor {
    fn prepare(&mut self, sample_rate_hz: f64, frames: u32, inputs: u32, channels: u32) -> bool {
        if !(8000.0..=384000.0).contains(&sample_rate_hz)
            || !(1..=4096).contains(&frames)
            || inputs != 0
            || !(1..=2).contains(&channels)
        {
            return false;
        }
        if self.sample_rate_hz != sample_rate_hz as f32 {
            self.sample_rate_hz = sample_rate_hz as f32;
            self.stereo = stereo_width::StereoWidth::new(self.sample_rate_hz);
        }
        self.reset();
        true
    }
    fn reset(&mut self) {
        self.performance.reset();
        self.stereo.reset();
        self.lower = lower_settings(&self.parameters);
        for (board, settings) in self
            .controllers
            .iter_mut()
            .zip([&self.parameters, &self.lower])
        {
            board.reset(settings, self.sample_rate_hz, &self.envelope_timing);
        }
    }
    fn set_parameter(&mut self, index: u32, value: f64) -> bool {
        let parameter_index = index as usize;
        if parameter_index == COMPUTUNE && (0.0..=1.0).contains(&value) {
            if value >= 0.5 {
                self.performance.computune.press();
            }
            return true;
        }
        if parameter_index >= PARAMETER_COUNT
            || matches!(parameter_index, COMPUTUNE | TUNING_PROGRESS)
            || !value.is_finite()
        {
            return false;
        }
        let mut setting = (value as f32).clamp(MINIMUM[parameter_index], MAXIMUM[parameter_index]);
        if STEP[parameter_index] == 1. {
            setting = setting.round();
        }
        if matches!(parameter_index, UPPER_PROGRAM | LOWER_PROGRAM)
            && setting >= 0.
            && self.parameters[parameter_index] != setting
        {
            select_patch(&mut self.parameters, parameter_index, setting as usize);
            self.refresh_coefficients();
            return true;
        }
        if self.parameters[parameter_index] != setting {
            self.parameters[parameter_index] = setting;
            if matches!(parameter_index, STEREO_WIDTH | STEREO_ECHO) {
                return true;
            }
            let enable_arp = parameter_index == ARPEGGIATOR_ENABLED && setting == 1.;
            if enable_arp {
                self.parameters[ASSIGN_MODE] = 3.;
            }
            if matches!(
                parameter_index,
                KEY_MODE | ASSIGN_MODE | ARPEGGIATOR_ENABLED | ARP_CLOCK
            ) {
                self.refresh_coefficients();
                if enable_arp || parameter_index == ASSIGN_MODE {
                    self.performance.change_assignment(&self.parameters);
                }
                if matches!(parameter_index, KEY_MODE | ARPEGGIATOR_ENABLED)
                    || (parameter_index == ARP_CLOCK && self.parameters[ARPEGGIATOR_ENABLED] == 1.)
                {
                    self.performance
                        .reassign(&self.parameters, parameter_index == KEY_MODE);
                }
            } else if matches!(parameter_index, BENDER_POSITION | PAD_PRESS) {
                self.lower[parameter_index] = setting;
                // Live gestures feed the summing nodes directly, outside the scanned controls.
                for board in &mut self.controllers {
                    board.settings[parameter_index] = setting;
                }
            } else {
                self.refresh_coefficients();
                if matches!(parameter_index, UPPER_HOLD | LOWER_HOLD) {
                    self.performance.update_hold(&self.parameters);
                }
            }
        }
        true
    }
    fn get_parameter(&self, index: u32) -> Option<f64> {
        match index as usize {
            COMPUTUNE => return Some(0.),
            TUNING_PROGRESS => return Some(self.performance.computune.progress().into()),
            _ => {}
        }
        self.parameters
            .get(index as usize)
            .map(|&setting| setting as f64)
    }
    fn load_preset(&mut self, id: &str) -> bool {
        if let Some(settings) = self.programs.recall(id) {
            self.parameters = settings;
            self.reset();
            return true;
        }
        let Some((_, parameters)) = built_in_programs().find(|(preset_id, _)| *preset_id == id)
        else {
            return false;
        };
        self.parameters = *parameters;
        self.reset();
        true
    }
    fn write_program_catalog(&mut self, destination: &mut [u8]) -> Option<usize> {
        self.programs.catalog(destination)
    }

    fn program_editing_capabilities(&self) -> u32 {
        rackforge_plugin_sdk::PROGRAM_EDIT_BASIC
            | rackforge_plugin_sdk::PROGRAM_EDIT_PREVIEW
            | rackforge_plugin_sdk::PROGRAM_EDIT_DECLARATIVE
    }

    fn begin_program_edit(&mut self, request: &[u8], destination: &mut [u8]) -> Option<usize> {
        self.programs.begin(&self.parameters, request, destination)
    }

    fn program_editor_view(&mut self, document: &[u8], destination: &mut [u8]) -> Option<usize> {
        program_editor::view(document, destination)
    }

    fn prepare_program_save(&mut self, document: &[u8], destination: &mut [u8]) -> Option<usize> {
        program_memory::prepare(document, destination)
    }

    fn install_program(&mut self, prepared: &[u8]) -> bool {
        self.programs.install(prepared)
    }

    fn preview_program(&mut self, prepared: &[u8]) -> bool {
        let Some(settings) = program_memory::preview(prepared) else {
            return false;
        };
        self.parameters = settings;
        self.reset();
        true
    }

    fn save_state(&self, destination: &mut [u8]) -> Option<usize> {
        patch_state::encode(&self.parameters, destination)
    }
    fn load_state(&mut self, data: &[u8]) -> bool {
        let Some(parameters) = patch_state::decode(data) else {
            return false;
        };
        self.parameters = parameters;
        self.reset();
        true
    }
    fn process(
        &mut self,
        _: &[f32],
        output: &mut [f32],
        events: &[MidiEvent],
        automation: &[ParameterEvent],
        frames: u32,
        _: u32,
        channels: u32,
    ) {
        if channels == 0 {
            return;
        }
        if channels != 2 {
            self.stereo.reset();
        }
        let mut midi = events.iter().peekable();
        let mut edits = automation.iter().peekable();
        for (frame_index, frame) in output
            .chunks_exact_mut(channels as usize)
            .take(frames as usize)
            .enumerate()
        {
            while let Some(event) = edits.next_if(|event| event.frame <= frame_index as u32) {
                self.set_parameter(event.index, event.value);
            }
            while let Some(event) = midi.next_if(|event| event.frame <= frame_index as u32) {
                if let [status, 120, 0..=127] = event.data
                    && status & 0xf0 == 0xb0
                    && event.length == 3
                {
                    self.stereo.reset();
                }
                self.performance
                    .handle_midi(event.data, event.length, &self.parameters);
            }
            if self.parameters[CONTROL_PATH] != 0. {
                for (board, settings) in self
                    .controllers
                    .iter_mut()
                    .zip([&self.parameters, &self.lower])
                {
                    board.advance(settings, self.sample_rate_hz, &self.envelope_timing);
                }
            }
            let [left, right] = self
                .performance
                .sample(&self.controllers, self.sample_rate_hz);
            if frame.len() == 2 {
                let output = self.stereo.route(
                    [left, right],
                    &self.parameters,
                    self.performance.computune.manual(),
                );
                frame.copy_from_slice(&output);
            } else {
                frame.fill((left + right) * 0.5);
            }
        }
    }
}
export_processor!(
    Rf8Processor,
    max_frames = 4096,
    max_input_channels = 0,
    max_output_channels = 2,
    max_midi_events = 256,
    max_parameter_events = 256,
    max_transfer_bytes = 65536
);

#[cfg(test)]
mod memory_tests;

#[cfg(test)]
mod assignment_tests;
#[cfg(test)]
mod part_tests;
