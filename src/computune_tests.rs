use super::*;
use crate::{
    OscillatorCalibration, Rf8Processor,
    oscillator::thermal::{ThermalBank, ThermalCoefficients},
    parameters::*,
};
use rackforge_plugin_sdk::{MidiEvent, Processor};

#[test]
fn scan_order_and_time_follow_audio_not_block_size() {
    for hz in [8000, 44100, 48000, 96000] {
        let mut tuning = Computune::default();
        let mut voices = std::array::from_fn(|_| Voice::default());
        let drift = Default::default();
        for (first, count) in [(1, 32), (33, 16)] {
            let mut elapsed = 0;
            for next in first..first + count {
                assert_eq!(tuning.progress(), next);
                tuning.press(); // Cannot restart a running pass.
                while tuning.progress() == next {
                    tuning.advance(&mut voices, &drift, hz as f32);
                    elapsed += 1;
                    assert!(elapsed <= hz * 3 + 1);
                }
            }
            assert_eq!(tuning.progress(), 0);
            assert!(
                (elapsed as f64 - f64::from(count) * NOMINAL_SECONDS * f64::from(hz)).abs() <= 1.
            );
            tuning.press();
        }
    }
}

#[test]
fn sixteen_independent_trims_correct_warm_scale_before_either_dac() {
    let mut panel = PANEL_DEFAULTS;
    panel[THERMAL_RISE_CELSIUS] = 12.;
    let mut bank = ThermalBank::default();
    let warm = bank.advance(&ThermalCoefficients::new(&panel, 300.));
    let mut voices = std::array::from_fn(|module| {
        let mut voice = Voice::default();
        voice.oscillators.calibration = std::array::from_fn(|side| {
            let n = (2 * module + side) as f64;
            OscillatorCalibration::from_errors_cents(20. - n, -30. + n).unwrap()
        });
        voice
    });
    let mut tuning = Computune::default();
    assert!(tuning.accept_note());
    tuning.advance(&mut voices, &Default::default(), 48000.);
    tuning.press();
    assert!(!tuning.accept_note());
    let mut elapsed = 0;
    while tuning.manual() {
        tuning.advance(&mut voices, &warm, 8000.);
        elapsed += 1;
        assert!(elapsed < 20000);
    }
    assert!(elapsed > 12000);
    let hotter = bank.advance(&ThermalCoefficients::new(&panel, 600.));
    for (module, voice) in voices.iter().enumerate() {
        for (side, trim) in voice.oscillators.calibration.iter().enumerate() {
            let (_, error) = trim.measure(warm[module][side], false).unwrap();
            assert!(error < 1e-8);
            assert!(trim.measure(hotter[module][side], false).unwrap().1 > 1.);
            for (bits, limit) in [(14, 0.38), (12, 1.5)] {
                for key in 24..=120 {
                    let volts = trim.converter_voltage(key, 0., bits);
                    let pitch = warm[module][side].apply(trim.effective_pitch(volts));
                    let target = (f64::from(key) - 12.) / 12.;
                    assert!((pitch - target).abs() * 1200. < limit);
                }
            }
        }
    }
}

#[test]
fn first_note_is_preserved_and_manual_tune_clears_held_notes_without_editing_programs() {
    let mut synth = Rf8Processor::default();
    assert!(synth.prepare(8000., 4096, 0, 1));
    let start = MidiEvent::new(0, [0x90, 60, 110], 3).unwrap();
    let mut audio = [0.; 4096];
    let mut state = [0; 4 + 4 * PARAMETER_COUNT];
    assert_eq!(synth.save_state(&mut state), Some(state.len()));
    let progress = TUNING_PROGRESS as u32;
    let button = COMPUTUNE as u32;
    assert!(!synth.set_parameter(progress, 1.));
    assert!(!synth.set_parameter(button, f64::NAN));
    assert_eq!(synth.get_parameter(progress), Some(1.));
    synth.process(&[], &mut audio, &[start], &[], 4096, 0, 1);
    assert_eq!(synth.get_parameter(progress), Some(0.));
    assert!(audio.iter().any(|v| v.abs() > 1e-4));
    assert!(synth.set_parameter(button, 1.));
    assert_eq!(synth.get_parameter(button), Some(0.));
    assert_eq!(synth.get_parameter(progress), Some(33.));
    synth.process(&[], &mut audio, &[], &[], 4096, 0, 1);
    assert!(audio[32..].iter().all(|&v| v == 0.));
    let mut after = [0; 4 + 4 * PARAMETER_COUNT];
    assert_eq!(synth.save_state(&mut after), Some(state.len()));
    assert_eq!(after, state);
    let step = synth.get_parameter(progress);
    assert!(synth.load_state(&state));
    assert_eq!(synth.get_parameter(progress), step);
    let during = MidiEvent::new(123, [0x90, 69, 110], 3).unwrap();
    synth.process(&[], &mut audio, &[during], &[], 4096, 0, 1);
    assert!(audio.iter().all(|&v| v == 0.));
    synth.process(&[], &mut audio, &[], &[], 4096, 0, 1);
    assert_eq!(synth.get_parameter(progress), Some(0.));
    assert!(synth.performance.voices.iter().all(|voice| voice.age == 0));
    synth.process(&[], &mut audio, &[start], &[], 4096, 0, 1);
    assert!(audio.iter().any(|v| v.abs() > 1e-4));
}

#[test]
fn out_of_range_holds_the_lamp_and_preserves_the_last_trim_until_acknowledged() {
    let mut panel = PANEL_DEFAULTS;
    panel[THERMAL_RISE_CELSIUS] = 15.;
    let drift = ThermalBank::default().advance(&ThermalCoefficients::new(&panel, 300.));
    let mut tuning = Computune::default();
    let mut voices = std::array::from_fn(|_| Voice::default());
    let extreme = OscillatorCalibration::from_errors_cents(-1199., -1199.).unwrap();
    voices[6].oscillators.calibration[1] = extreme;
    tuning.accept_note();
    tuning.advance(&mut voices, &drift, 48000.);
    assert_eq!(tuning.progress(), 49 + 13);
    assert_eq!(voices[6].oscillators.calibration[1], extreme);
    assert!(!tuning.accept_note());
    tuning.advance(&mut voices, &drift, 48000.);
    assert_eq!(tuning.progress(), 49 + 13);
    tuning.press();
    assert_eq!(tuning.progress(), 15);
}

#[test]
fn warm_tune_survives_reset_then_bypasses_with_the_thermal_model() {
    let mut synth = Rf8Processor::default();
    assert!(synth.prepare(8000., 4096, 0, 1));
    assert!(synth.set_parameter(THERMAL_RISE_CELSIUS as u32, 15.));
    let mut block = [0.; 4096];
    let note = MidiEvent::new(0, [0x90, 72, 96], 3).unwrap();
    synth.process(&[], &mut block, &[note], &[], 4096, 0, 1);
    let before = synth.performance.voices[7].oscillators.calibration[1];
    assert!(synth.set_parameter(COMPUTUNE as u32, 1.));
    for _ in 0..3 {
        synth.process(&[], &mut block, &[], &[], 4096, 0, 1);
    }
    assert_eq!(synth.get_parameter(TUNING_PROGRESS as u32), Some(0.));
    let after = synth.performance.voices[7].oscillators.calibration[1];
    assert_ne!(before, after);
    synth.reset();
    assert_eq!(
        synth.performance.voices[7].oscillators.calibration[1],
        after
    );
    assert!(synth.set_parameter(THERMAL_RISE_CELSIUS as u32, 0.));
    synth.process(&[], &mut block, &[], &[], 1, 0, 1);
    for voice in &synth.performance.voices {
        assert_eq!(
            voice.oscillators.calibration,
            [OscillatorCalibration::default(); 2]
        );
    }
}
