use crate::{NoiseCalibration, Rf8Processor, parameters::*};
use rackforge_plugin_sdk::{MidiEvent, ParameterEvent, Processor};

fn instrument() -> Rf8Processor {
    let mut synth = Rf8Processor::default();
    assert!(synth.prepare(44100., 4096, 0, 1));
    for (index, value) in [
        (OSCILLATOR_TWO_WAVEFORM, 3.),
        (OSCILLATOR_MIX, 1.),
        (LFO_SHAPE, 3.),
        (LFO_RATE_HZ, 40.),
        (FILTER_LFO_DEPTH, 0.3),
    ] {
        assert!(synth.set_parameter(index as u32, value));
    }
    synth
}

#[test]
fn noise_and_range_events_are_sample_accurate_across_blocks() {
    let notes: Vec<_> = (60..68)
        .map(|key| MidiEvent::new(0, [144, key, 100], 3).unwrap())
        .collect();
    let edits = |frame| {
        [NOISE_BOARD, LOWER_NOISE_BOARD, OSCILLATOR_TWO_LOW_RANGE].map(|index| ParameterEvent {
            frame,
            index: index as u32,
            value: 1.,
        })
    };
    let mut full = [0.; 2048];
    let mut split = [0.; 2048];
    instrument().process(&[], &mut full, &notes, &edits(719), 2048, 0, 1);
    let mut synth = instrument();
    synth.process(&[], &mut split[..719], &notes, &[], 719, 0, 1);
    synth.process(&[], &mut split[719..], &[], &edits(0), 1329, 0, 1);
    assert!(full == split);
    assert!(full[1000..].iter().any(|x| x.abs() > 0.001));
}

#[test]
fn muting_the_lower_controller_changes_only_voices_five_through_eight() {
    let render = |count: u8, mute: bool| {
        let mut synth = instrument();
        let nominal = NoiseCalibration::default();
        if mute {
            synth.set_noise_calibration([nominal, nominal.with_source_ratio(0.).unwrap()]);
        }
        let notes: Vec<_> = (60..60 + count)
            .map(|key| MidiEvent::new(0, [144, key, 100], 3).unwrap())
            .collect();
        let mut output = [0.; 1024];
        synth.process(&[], &mut output, &notes, &[], 1024, 0, 1);
        output
    };
    assert!(render(4, false) == render(4, true));
    assert!(render(5, false) != render(5, true));
}

#[test]
fn version_ten_programs_preserve_both_board_choices_and_default_to_follow() {
    let mut synth = instrument();
    for upper in [0_f32, 1.] {
        let mut previous = b"RF8\x0a".to_vec();
        for value in &synth.parameters[..58] {
            previous.extend(value.to_le_bytes());
        }
        previous.extend(upper.to_le_bytes());
        assert!(synth.set_parameter(LOWER_NOISE_BOARD as u32, 2.));
        assert!(synth.load_state(&previous));
        assert_eq!(synth.parameters[NOISE_BOARD], upper);
        assert_eq!(synth.parameters[LOWER_NOISE_BOARD], 0.);
        for lower in [0., 1., 2.] {
            assert!(synth.set_parameter(LOWER_NOISE_BOARD as u32, lower));
            let mut state = [0; 4 + 4 * PARAMETER_COUNT];
            assert_eq!(synth.save_state(&mut state), Some(state.len()));
            assert_eq!(&state[..4], b"RF8\x13");
            assert_eq!(&state[4..240], &previous[4..]);
            let mut recalled = Rf8Processor::default();
            assert!(recalled.load_state(&state));
            assert_eq!(synth.parameters, recalled.parameters);
            assert!(!recalled.load_state(&state[..240]));
            for invalid in [f32::NAN, -1., 0.5, 3.] {
                state[240..244].copy_from_slice(&invalid.to_le_bytes());
                assert!(!recalled.load_state(&state));
                assert_eq!(synth.parameters, recalled.parameters);
            }
        }
    }
}

#[test]
fn replacing_one_controller_preserves_the_other_groups_noise_and_common_lfo() {
    let render = |upper, lower, count: u8| {
        let mut synth = instrument();
        for (index, value) in [
            (NOISE_BOARD, upper),
            (LOWER_NOISE_BOARD, lower),
            (OSCILLATOR_TWO_LOW_RANGE, 1.),
        ] {
            assert!(synth.set_parameter(index as u32, value));
        }
        let notes: Vec<_> = (60..60 + count)
            .map(|key| MidiEvent::new(0, [144, key, 100], 3).unwrap())
            .collect();
        let mut output = [0.; 2048];
        synth.process(&[], &mut output, &notes, &[], 2048, 0, 1);
        output
    };
    for (upper, same, opposite) in [(0., 1., 2.), (1., 2., 1.)] {
        assert!(render(upper, 0., 5) == render(upper, same, 5));
        assert!(render(upper, same, 4) == render(upper, opposite, 4));
        assert!(render(upper, same, 5) != render(upper, opposite, 5));
    }
}
