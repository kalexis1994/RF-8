//! Isolated continuous and scanned tests through the complete RF-8 signal path.
use crate::edges::RATE_HZ;
use rackforge_plugin_sdk::{MidiEvent, Processor};
use rf8::{EnvelopeCalibration, LfoCalibration, Rf8Processor, ScanCalibration};

#[allow(dead_code)]
#[path = "../../src/parameters.rs"]
mod controls;
use controls::*;

#[derive(Clone, Copy, Debug)]
pub enum Path {
    Continuous,
    Scanned,
    Fitted {
        code: u8,
        semitones: f64,
        rate_ratio: f64,
    },
}

#[derive(Clone, Copy, Debug)]
pub enum Source {
    Lfo,
    Manual,
    Envelope,
}

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub width: f64,
    pub depth: f64,
    pub rate_hz: f64,
    pub vibrato_semitones: f64,
    pub source: Source,
}

impl Settings {
    pub fn render(self, timing: EnvelopeCalibration, path: Path) -> Vec<f32> {
        const BLOCK: usize = 128;
        let mut processor = Rf8Processor::default();
        assert!(processor.prepare(RATE_HZ as f64, BLOCK as u32, 0, 1));
        let mut panel = PANEL_DEFAULTS;
        for (index, value) in [
            (OSCILLATOR_ONE_WAVEFORM, 2.),
            (OSCILLATOR_MIX, 0.),
            (
                CONTROL_PATH,
                if !matches!(path, Path::Continuous) {
                    1.
                } else {
                    0.
                },
            ),
            (HIGHPASS_CUTOFF, 0.),
            (FILTER_CUTOFF, 1.),
            (RESONANCE, 0.),
            (KEYBOARD_TRACKING, 0.),
            (FILTER_ENVELOPE_DEPTH, 0.),
            (FILTER_LFO_DEPTH, 0.),
            (ENVELOPE_ONE_ATTACK, 0.),
            (ENVELOPE_ONE_DECAY, 1.),
            (ENVELOPE_ONE_SUSTAIN, 0.),
            (ENVELOPE_TWO_ATTACK, 0.),
            (ENVELOPE_TWO_SUSTAIN, 1.),
            (PULSE_WIDTH, self.width),
            (PULSE_WIDTH_MODULATION, self.depth),
            (PWM_SOURCE, self.source as u8 as f64),
            (LFO_RATE_HZ, self.rate_hz),
            (VIBRATO_DEPTH, self.vibrato_semitones),
        ] {
            assert!((MINIMUM[index]..=MAXIMUM[index]).contains(&(value as f32)));
            panel[index] = value as f32;
        }
        for (index, value) in panel.into_iter().enumerate() {
            assert!(processor.set_parameter(index as u32, value.into()));
        }
        processor.set_envelope_calibration([[timing, EnvelopeCalibration::default()]; 8]);
        if let Path::Fitted {
            code,
            semitones,
            rate_ratio,
        } = path
        {
            let profile = ScanCalibration::module()
                .with_vibrato_anchor(code, semitones)
                .unwrap();
            processor.set_scan_calibration([profile; 2], ScanCalibration::pitch());
            processor.set_lfo_calibration(
                LfoCalibration::default()
                    .with_timing_capacitance_nf(47. * rate_ratio)
                    .unwrap(),
            );
        }
        processor.reset();
        let (key, seconds) = if matches!(self.source, Source::Manual) {
            (60, 1)
        } else {
            (48, 7)
        };
        let mut audio = vec![0.; seconds * RATE_HZ];
        let gate = [MidiEvent::new(0, [0x90, key, 96], 3).unwrap()];
        for (index, block) in audio.chunks_mut(BLOCK).enumerate() {
            let events = if index == 0 { &gate[..] } else { &[] };
            processor.process(&[], block, events, &[], block.len() as u32, 0, 1);
        }
        audio
    }
}
