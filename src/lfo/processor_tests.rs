use super::*;
use crate::Rf8Processor;
use rackforge_plugin_sdk::{MidiEvent, ParameterEvent, Processor};

fn midi(frame: u32, bytes: [u8; 3]) -> MidiEvent {
    MidiEvent::new(frame, bytes, 3).unwrap()
}

#[test]
fn states_before_delay_keep_their_original_controls() {
    let mut processor = Rf8Processor::default();
    for (_, values) in legacy_programs::<52>() {
        let mut state = b"RF8\x07".to_vec();
        for value in &values[..52] {
            state.extend(value.to_le_bytes());
        }
        assert!(processor.set_parameter(LFO_DELAY_SECONDS as u32, 3.));
        assert!(processor.load_state(&state));
        assert_eq!(processor.parameters, values);
        assert_eq!(processor.parameters[LFO_DELAY_SECONDS], 0.);
        let mut latest = [0; 4 + 4 * PARAMETER_COUNT];
        assert_eq!(processor.save_state(&mut latest), Some(latest.len()));
        assert_eq!(&latest[..4], b"RF8\x13");
        assert_eq!(&latest[4..212], &state[4..]);
        for invalid in [f32::NAN, -0.01, 4.01] {
            latest[212..216].copy_from_slice(&invalid.to_le_bytes());
            assert!(!processor.load_state(&latest));
            assert_eq!(processor.parameters, values);
        }
    }
}

#[test]
fn delay_tracks_the_first_gate_and_sustain_without_restarting_phase() {
    let mut instrument = Rf8Processor::default();
    instrument.set_parameter(CONTROL_PATH as u32, 0.);
    instrument.set_parameter(LFO_DELAY_SECONDS as u32, 1.);
    let mut block = |bytes| {
        instrument.process(&[], &mut [0.; 480], &[midi(0, bytes)], &[], 480, 0, 1);
        let lfo = &instrument.performance.lfo;
        (lfo.progress.unwrap(), lfo.core.triangle_volts)
    };
    let (first, phase) = block([144, 60, 90]);
    assert!((first - 0.01).abs() < 1e-10);
    assert!(block([144, 64, 90]).0 > first);
    block([176, 64, 127]);
    block([128, 60, 0]);
    block([128, 64, 0]);
    assert!((block([144, 67, 90]).0 - 0.06).abs() < 1e-10);
    block([176, 64, 0]);
    block([128, 67, 0]);
    let (again, later) = block([144, 65, 90]);
    assert_eq!(again, first);
    assert_ne!(phase, later);
}

#[test]
fn all_four_destinations_receive_the_delayed_signal() {
    for (destination, depth) in [
        (VIBRATO_DEPTH, 1.),
        (PULSE_WIDTH_MODULATION, 0.4),
        (FILTER_LFO_DEPTH, 0.8),
        (VCA_LFO_MODULATION, 3.),
    ] {
        let render = |amount, delay, waveform| {
            let mut processor = Rf8Processor::default();
            for (index, value) in [
                (VIBRATO_DEPTH, 0.),
                (PULSE_WIDTH_MODULATION, 0.),
                (FILTER_LFO_DEPTH, 0.),
                (OSCILLATOR_ONE_WAVEFORM, 2.),
                (PWM_SOURCE, 0.),
                (LFO_SHAPE, waveform),
                (LFO_DELAY_SECONDS, delay),
                (destination, amount),
            ] {
                assert!(processor.set_parameter(index as u32, value));
            }
            let mut output = [0.; 2048];
            processor.process(
                &[],
                &mut output,
                &[midi(0, [144, 60, 100])],
                &[],
                2048,
                0,
                1,
            );
            output
        };
        let plain = render(0., 0., 2.);
        assert!(plain.iter().any(|v| v.abs() > 0.001));
        let delayed = render(depth, 4., 2.);
        if destination == PULSE_WIDTH_MODULATION {
            // R126 biases PWM even while the delayed LM-26 return is silent.
            assert!(delayed != plain);
            assert!(
                delayed == render(depth, 4., 0.),
                "LFO shape leaked during PWM delay"
            );
        } else {
            assert!(delayed == plain, "premature modulation at {destination}");
        }
        assert!(
            render(depth, 0., 2.) != delayed,
            "missing modulation at {destination}"
        );
    }
}

#[test]
fn delayed_noise_and_rate_automation_are_identical_across_block_splits() {
    let mut first = Rf8Processor::default();
    first.set_parameter(LFO_DELAY_SECONDS as u32, 0.01);
    first.set_parameter(LFO_RATE_HZ as u32, 40.);
    first.set_parameter(LFO_SHAPE as u32, 3.);
    first.set_parameter(VIBRATO_DEPTH as u32, 6.);
    let mut other = Rf8Processor::default();
    let mut state = [0; 4 + 4 * PARAMETER_COUNT];
    first.save_state(&mut state);
    assert!(other.load_state(&state));
    assert_eq!(first.parameters, other.parameters);
    let mut reference = [0.; 4096];
    let mut split = [0.; 4096];
    let commands = |frame| {
        [
            (LFO_RATE_HZ, 20.),
            (LFO_DELAY_SECONDS, 0.02),
            (VCA_LFO_MODULATION, 2.),
        ]
        .map(|(index, value)| ParameterEvent {
            index: index as u32,
            frame,
            value,
        })
    };
    let start = midi(9, [144, 59, 96]);
    first.process(
        &[],
        &mut reference,
        &[start, midi(909, [176, 1, 93])],
        &commands(909),
        4096,
        0,
        1,
    );
    other.process(&[], &mut split[..909], &[start], &[], 909, 0, 1);
    other.process(
        &[],
        &mut split[909..],
        &[midi(0, [176, 1, 93])],
        &commands(0),
        3187,
        0,
        1,
    );
    assert!(reference == split);
    assert!(reference.iter().any(|value| value.abs() > 0.01));
    assert_ne!(first.performance.lfo.core.hold_volts, 0.);
}

#[test]
fn board_settings_survive_recall_prepare_and_all_sound_off() {
    let profile = LfoCalibration::from_trims(33., 75e3, 3.7).unwrap();
    let mut processor = Rf8Processor::default();
    processor.set_lfo_calibration(profile);
    assert!(processor.prepare(44100., 128, 0, 1));
    assert!(processor.load_preset("jp-31"));
    processor.process(
        &[],
        &mut [0.; 128],
        &[midi(0, [176, 120, 0])],
        &[],
        128,
        0,
        1,
    );
    assert_eq!(processor.performance.lfo.calibration, profile);
}

#[test]
fn solo_keeps_the_delay_running_until_the_last_gate_closes() {
    let mut synth = Rf8Processor::default();
    synth.set_parameter(ASSIGN_MODE as u32, 0.);
    synth.set_parameter(LFO_DELAY_SECONDS as u32, 1.);
    let mut block = |bytes| {
        synth.process(&[], &mut [0.; 480], &[midi(0, bytes)], &[], 480, 0, 1);
        synth.performance.lfo.progress.unwrap()
    };
    let first = block([144, 72, 90]);
    for (step, message) in [[144, 60, 90], [128, 60, 0], [144, 72, 90], [128, 72, 0]]
        .into_iter()
        .enumerate()
    {
        assert!((block(message) - (step + 2) as f64 * first).abs() < 1e-10);
    }
    assert_eq!(block([144, 60, 90]), first);
}
