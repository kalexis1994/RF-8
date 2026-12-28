use super::*;
use crate::{Rf8Processor, parameters::*, voice::Voice};
use rackforge_plugin_sdk::{MidiEvent, ParameterEvent, Processor};

#[test]
fn version_six_preserves_every_value_and_defaults_all_three_switches() {
    let mut processor = Rf8Processor::default();
    for &(_, values) in FACTORY_PROGRAMS {
        let mut saved = b"RF8\x06".to_vec();
        for value in &values[..49] {
            saved.extend(value.to_le_bytes());
        }
        for index in 49..52 {
            assert!(processor.set_parameter(index, 1.));
        }
        assert!(processor.load_state(&saved));
        assert_eq!(processor.parameters, values);
        assert_eq!(processor.parameters[49..52], [0.; 3]);
        let mut state = [0; 4 + 4 * PARAMETER_COUNT];
        assert_eq!(processor.save_state(&mut state), Some(state.len()));
        assert_eq!(&state[..4], b"RF8\x0e");
        assert_eq!(&state[4..200], &saved[4..]);
        assert!(!processor.load_state(&state[..200]));
        state[204..208].copy_from_slice(&0.5f32.to_le_bytes());
        assert!(!processor.load_state(&state));
        assert_eq!(processor.parameters, values);
    }
}

#[test]
fn early_release_and_voice_steal_resume_at_the_actual_capacitor_voltage() {
    let mut voice = Voice::default();
    let shape = Controller::default().advance(&ControllerRates::new(
        &FACTORY_PROGRAMS[0].1,
        48000.,
        &Default::default(),
    ))[0];
    voice.start(52, 1);
    for _ in 0..20 {
        voice.envelopes[0].advance(true, shape);
    }
    let initial = voice.envelopes[0].volts;
    voice.envelopes[0].advance(false, shape);
    let remaining = voice.envelopes[0].volts;
    assert!(remaining > 0. && remaining < initial);
    voice.start(72, 2);
    assert_eq!(voice.envelopes[0].volts, remaining);
    voice.envelopes[0].advance(true, shape);
    let rising = voice.envelopes[0].volts;
    assert!(rising > remaining);
    voice.start(79, 3);
    assert_eq!(voice.envelopes[0].volts, rising);
}

fn note(frame: u32, key: u8, status: u8) -> MidiEvent {
    MidiEvent::new(frame, [status, key, 100], 3).unwrap()
}

#[test]
fn envelope_one_continues_to_discharge_after_amplitude_goes_quiet() {
    let mut processor = Rf8Processor::default();
    processor.set_parameter(ENVELOPE_ONE_RELEASE as u32, 1.);
    processor.set_parameter(ENVELOPE_TWO_RELEASE as u32, 0.);
    let mut out = [0.; 2048];
    processor.process(
        &[],
        &mut out,
        &[note(0, 55, 144), note(800, 55, 128)],
        &[],
        2048,
        0,
        1,
    );
    let voice = &processor.performance.voices[0];
    assert!(!voice.active);
    let before = voice.envelopes[0].volts;
    processor.process(&[], &mut out, &[], &[], 2048, 0, 1);
    let after = processor.performance.voices[0].envelopes[0].volts;
    assert!(after > 0. && after < before);
    assert_eq!(out, [0.; 2048]);
}

#[test]
fn physical_profiles_and_time_curves_survive_reset_recall_and_reassignment() {
    let profiles = std::array::from_fn(|voice| {
        std::array::from_fn(|chip| {
            EnvelopeCalibration::from_components(61. + (voice * 2 + chip) as f64, 1., 15.).unwrap()
        })
    });
    let mut processor = Rf8Processor::default();
    processor.set_envelope_calibration(profiles);
    let fixed = EnvelopeTiming::from_seconds([1.; 5], [1.; 5], [1.; 5]).unwrap();
    processor.set_envelope_timing([fixed; 2]);
    assert!(processor.prepare(48000., 4096, 0, 1));
    assert!(processor.load_preset("ember"));
    let notes: Vec<_> = (48..59).map(|key| note(0, key, 144)).collect();
    processor.process(&[], &mut [0.; 480], &notes, &[], 480, 0, 1);
    for (voice, expected) in processor.performance.voices.iter().zip(profiles) {
        for (chip, profile) in voice.envelopes.iter().zip(expected) {
            assert_eq!(chip.calibration, profile);
            let volts = 15. * (1. - 3f64.powf(-0.01 * profile.speed));
            assert!((chip.volts - volts).abs() < 1e-9);
        }
    }
}

#[test]
fn switch_automation_and_retrigger_are_independent_of_block_boundaries() {
    let mut instrument = Rf8Processor::default();
    let mut split = Rf8Processor::default();
    let changes = |frame| {
        [
            ENVELOPE_ONE_POLARITY,
            ENVELOPE_ONE_KEY_FOLLOW,
            ENVELOPE_TWO_KEY_FOLLOW,
        ]
        .map(|index| ParameterEvent {
            frame,
            index: index as u32,
            value: 1.,
        })
    };
    let mut expected = [0.; 2048];
    let mut actual = [0.; 2048];
    let mut notes: Vec<_> = (48..56).map(|key| note(0, key, 144)).collect();
    notes.push(note(707, 75, 144));
    instrument.process(&[], &mut expected, &notes, &changes(707), 2048, 0, 1);
    split.process(&[], &mut actual[..707], &notes[..8], &[], 707, 0, 1);
    split.process(
        &[],
        &mut actual[707..],
        &[note(0, 75, 144)],
        &changes(0),
        1341,
        0,
        1,
    );
    assert_eq!(expected, actual);
    let mut state = [0; 4 + 4 * PARAMETER_COUNT];
    instrument.save_state(&mut state);
    assert!(split.load_state(&state));
    assert_eq!(split.parameters[49..52], [1.; 3]);
}

#[test]
fn only_the_selected_env_one_paths_respond_to_inversion() {
    let render = |inverted, pitch, pwm, source, depth| {
        let mut processor = Rf8Processor::default();
        for (parameter, value) in [
            (ENVELOPE_ONE_POLARITY, inverted),
            (PITCH_ENVELOPE_DEPTH, pitch),
            (OSCILLATOR_ONE_WAVEFORM, 2.),
            (PWM_SOURCE, 2.),
            (PULSE_WIDTH_MODULATION, pwm),
            (FILTER_ENVELOPE_SOURCE, source),
            (FILTER_ENVELOPE_DEPTH, depth),
        ] {
            assert!(processor.set_parameter(parameter as u32, value));
        }
        let mut out = [0.; 2048];
        processor.process(&[], &mut out, &[note(0, 60, 144)], &[], 2048, 0, 1);
        out
    };
    for (pitch, pwm, source, depth, affected) in [
        (0., 0., 1., 0.4, false),
        (0., 0., 0., 0.4, true),
        (0., 0.5, 1., 0., true),
        (0.25, 0., 1., 0., true),
    ] {
        assert_eq!(
            render(0., pitch, pwm, source, depth) != render(1., pitch, pwm, source, depth),
            affected
        );
    }
}
