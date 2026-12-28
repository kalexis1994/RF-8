use super::*;

fn set(synth: &mut Rf8Processor, index: usize, value: f64) {
    assert!(synth.set_parameter(index as u32, value));
}

fn event(synth: &mut Rf8Processor, bytes: [u8; 3]) {
    synth.performance.handle_midi(bytes, 3, &synth.parameters);
}

fn gates(synth: &Rf8Processor, part: usize) -> Vec<u8> {
    synth.performance.voices[part * 4..part * 4 + 4]
        .iter()
        .filter(|v| v.gate)
        .map(|v| v.key)
        .collect()
}

#[test]
fn sound_sets_can_be_mixed_without_recalling_performance_settings() {
    let mut synth = Rf8Processor::default();
    for mode in [1., 2.] {
        set(&mut synth, KEY_MODE, mode);
        for (index, &(_, settings)) in SOUND_SET_PROGRAMS.iter().enumerate() {
            let address = (FACTORY_PROGRAMS.len() + index) as f64;
            let upper_before = synth.parameters;
            set(&mut synth, LOWER_PROGRAM, address);
            for &(upper, lower) in PART_BINDINGS {
                assert_eq!(synth.parameters[lower], settings[upper]);
                assert_eq!(synth.parameters[upper], upper_before[upper]);
            }
            set(&mut synth, UPPER_PROGRAM, address);
            assert_eq!(synth.parameters[KEY_MODE], mode as f32);
            assert_eq!(synth.parameters[ASSIGN_MODE], 2.);
            for &(upper, lower) in PART_BINDINGS {
                assert_eq!(synth.parameters[upper], settings[upper]);
                assert_eq!(synth.parameters[lower], settings[upper]);
            }
        }
    }
}

#[test]
fn dual_layers_four_pairs_and_respects_held_key_priority() {
    let mut synth = Rf8Processor::default();
    set(&mut synth, KEY_MODE, 1.);
    for key in 48..53 {
        event(&mut synth, [144, key, 96]);
    }
    for side in 0..2 {
        assert_eq!(gates(&synth, side), [48, 49, 50, 51]);
    }
    event(&mut synth, [128, 49, 0]);
    event(&mut synth, [144, 57, 99]);
    assert_eq!(gates(&synth, 0), [48, 57, 50, 51]);
    assert_eq!(gates(&synth, 0), gates(&synth, 1));
    set(&mut synth, LOWER_HOLD, 1.);
    event(&mut synth, [128, 57, 0]);
    assert_eq!(gates(&synth, 1).len(), 4);
    set(&mut synth, LOWER_HOLD, 0.);
    assert_eq!(gates(&synth, 0).len(), 3);
    assert_eq!(gates(&synth, 1).len(), 3);
}

#[test]
fn split_owns_boundary_and_releases_notes_after_moving_it() {
    let mut synth = Rf8Processor::default();
    set(&mut synth, KEY_MODE, 2.);
    for key in 56..64 {
        event(&mut synth, [144, key, 64]);
    }
    assert_eq!(gates(&synth, 0), [60, 61, 62, 63]);
    assert_eq!(gates(&synth, 1), [56, 57, 58, 59]);
    set(&mut synth, SPLIT_POINT, 72.);
    event(&mut synth, [176, 64, 127]);
    for key in 56..64 {
        event(&mut synth, [128, key, 0]);
    }
    assert!(gates(&synth, 0).is_empty());
    assert_eq!(gates(&synth, 1).len(), 4);
    event(&mut synth, [176, 64, 0]);
    assert!(gates(&synth, 1).is_empty());
}

#[test]
fn split_arp_clock_and_latch_do_not_gate_upper() {
    let mut synth = Rf8Processor::default();
    set(&mut synth, KEY_MODE, 2.);
    event(&mut synth, [144, 72, 84]);
    let age = synth.performance.voices[0].age;
    set(&mut synth, ARPEGGIATOR_ENABLED, 1.);
    set(&mut synth, ARP_CLOCK, 1.);
    set(&mut synth, LOWER_HOLD, 1.);
    event(&mut synth, [144, 52, 90]);
    event(&mut synth, [128, 52, 0]);
    event(&mut synth, [176, 119, 127]);
    assert_eq!(gates(&synth, 1), [52]);
    event(&mut synth, [176, 119, 0]);
    assert!(gates(&synth, 1).is_empty());
    event(&mut synth, [176, 119, 127]);
    assert_eq!(gates(&synth, 1), [52]);
    set(&mut synth, LOWER_HOLD, 0.);
    assert!(gates(&synth, 1).is_empty());
    assert_eq!(gates(&synth, 0), [72]);
    assert_eq!(age, synth.performance.voices[0].age);
}

#[test]
fn independent_program_edits_survive_whole_and_state_recall() {
    let mut synth = Rf8Processor::default();
    set(&mut synth, KEY_MODE, 2.);
    set(&mut synth, UPPER_PROGRAM, 20.);
    set(&mut synth, LOWER_PROGRAM, 16.);
    for &(upper, lower) in PART_BINDINGS {
        assert_eq!(synth.parameters[upper], FACTORY_PROGRAMS[20].1[upper]);
        assert_eq!(synth.parameters[lower], FACTORY_PROGRAMS[16].1[upper]);
        assert_eq!(synth.lower[upper], synth.parameters[lower]);
    }
    set(&mut synth, LOWER_FILTER_CUTOFF, 0.125);
    set(&mut synth, FILTER_CUTOFF, 0.875);
    set(&mut synth, PORTAMENTO_MODE, 2.);
    set(&mut synth, PORTAMENTO_TIME, 0.35);
    set(&mut synth, PART_BALANCE, 0.6);
    let mut state = [0; 4 + 4 * PARAMETER_COUNT];
    assert_eq!(synth.lower[PORTAMENTO_MODE], 0.);
    assert_eq!(synth.save_state(&mut state), Some(state.len()));
    let expected = synth.parameters;
    set(&mut synth, KEY_MODE, 0.);
    assert_eq!(synth.lower[FILTER_CUTOFF], 0.875);
    assert!(synth.load_state(&state));
    assert_eq!(synth.parameters, expected);
    assert_eq!(synth.lower[FILTER_CUTOFF], 0.125);
    assert_eq!(synth.controllers[1].settings[PORTAMENTO_MODE], 0.);
    set(&mut synth, KEY_MODE, 1.);
    assert_eq!(synth.lower[PORTAMENTO_MODE], 2.);
}

#[test]
fn previous_states_start_whole_with_matching_edit_buffers() {
    let mut synth = Rf8Processor::default();
    let mut bytes = b"RF8\x10".to_vec();
    for setting in &FACTORY_PROGRAMS[20].1[..78] {
        bytes.extend(setting.to_le_bytes());
    }
    assert!(synth.load_state(&bytes));
    assert_eq!(synth.parameters[KEY_MODE], 0.);
    assert_eq!(synth.parameters[PART_BALANCE], 0.5);
    assert_eq!(synth.parameters[PORTAMENTO_MODE], 0.);
    assert_eq!(synth.parameters[UPPER_PROGRAM], -1.);
    for &(upper, lower) in PART_BINDINGS {
        assert_eq!(synth.parameters[upper], synth.parameters[lower]);
    }
}

fn stereo(jack: usize, balance: f64, mode: f64, block: usize) -> Vec<f32> {
    let mut synth = Rf8Processor::default();
    for (index, value) in [
        (KEY_MODE, mode),
        (UPPER_PROGRAM, 20.),
        (LOWER_PROGRAM, 16.),
        // Open both contours before the first short test note is released.
        (LOWER_ENVELOPE_ONE_ATTACK, 0.),
        (LOWER_ENVELOPE_TWO_ATTACK, 0.),
        (PART_BALANCE, balance),
        (OUTPUT_JACK, jack as f64),
        (PORTAMENTO_MODE, 1.),
        (PORTAMENTO_TIME, 0.3),
    ] {
        set(&mut synth, index, value);
    }
    let mut output = vec![0.; 4096];
    for (i, chunk) in output.chunks_mut(block * 2).enumerate() {
        let events: Vec<_> = [
            (0, [144, 48, 80]),
            (173, [144, 68, 110]),
            (990, [128, 48, 0]),
            (1250, [144, 53, 80]),
        ]
        .into_iter()
        .filter(|(frame, _)| frame / block == i)
        .map(|(frame, bytes)| MidiEvent::new((frame % block) as u32, bytes, 3).unwrap())
        .collect();
        synth.process(&[], chunk, &events, &[], (chunk.len() / 2) as u32, 0, 2);
    }
    output
}

#[test]
fn separate_jacks_isolate_parts_and_mix_is_mono() {
    let peak = |samples: &[f32], channel| {
        samples
            .iter()
            .skip(channel)
            .step_by(2)
            .map(|x| x.abs())
            .fold(0., f32::max)
    };
    for jack in [1, 2] {
        let lower = stereo(jack, 0., 2., 128);
        let upper = stereo(jack, 1., 2., 128);
        assert!(peak(&lower, 0) > 1e-5 && peak(&upper, 1) > 1e-5);
        assert_eq!(peak(&lower, 1), 0.);
        assert_eq!(peak(&upper, 0), 0.);
    }
    let mixed = stereo(0, 0.5, 1., 2048);
    assert!(
        mixed
            .as_chunks::<2>()
            .0
            .iter()
            .all(|pair| pair[0] == pair[1])
    );
    assert_eq!(mixed, stereo(0, 0.5, 1., 97));
    assert_eq!(stereo(1, 0., 0., 128), stereo(1, 1., 0., 128));
}

#[test]
fn upper_only_portamento_changes_reassigned_upper_voices_without_moving_lower() {
    let run = |mode, scan| {
        let mut synth = Rf8Processor::default();
        for (index, value) in [
            (KEY_MODE, 2.),
            (OUTPUT_JACK, 1.),
            (PORTAMENTO_MODE, mode),
            (PORTAMENTO_TIME, 0.9),
            (CONTROL_PATH, scan),
        ] {
            set(&mut synth, index, value);
        }
        let mut messages = Vec::new();
        for frame in [0, 620] {
            let offset = if frame == 0 { 0 } else { 7 };
            for key in [40, 41, 42, 43, 60, 61, 62, 63] {
                messages.push(MidiEvent::new(frame, [144, key + offset, 90], 3).unwrap());
            }
            for key in [40, 41, 42, 43, 60, 61, 62, 63] {
                messages.push(MidiEvent::new(frame + 600, [128, key + offset, 0], 3).unwrap());
            }
        }
        let mut samples = vec![0.; 3072];
        synth.process(&[], &mut samples, &messages, &[], 1536, 0, 2);
        samples
    };
    for scan in [0., 1., 2.] {
        let off = run(0., scan);
        let upper = run(2., scan);
        let both = run(1., scan);
        let channel = |samples: &[f32], ch: usize| {
            samples
                .iter()
                .skip(1800 + ch)
                .step_by(2)
                .copied()
                .collect::<Vec<_>>()
        };
        assert_eq!(channel(&upper, 0), channel(&off, 0));
        assert_eq!(channel(&upper, 1), channel(&both, 1));
        assert_ne!(channel(&upper, 1), channel(&off, 1));
        assert_ne!(channel(&upper, 0), channel(&both, 0));
    }
}
