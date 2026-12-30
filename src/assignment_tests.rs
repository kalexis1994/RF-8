use super::*;

fn instrument(key_mode: u8, assignment: u8) -> Rf8Processor {
    let mut synth = Rf8Processor::default();
    assert!(synth.set_parameter(KEY_MODE as u32, key_mode.into()));
    assert!(synth.set_parameter(ASSIGN_MODE as u32, assignment.into()));
    synth
}

fn event(synth: &mut Rf8Processor, bytes: [u8; 3]) {
    synth.performance.handle_midi(bytes, 3, &synth.parameters);
}

fn press(synth: &mut Rf8Processor, key: u8) {
    event(synth, [144, key, 100]);
}

fn lift(synth: &mut Rf8Processor, key: u8) {
    event(synth, [128, key, 0]);
}

fn gates_in_order(synth: &Rf8Processor) -> Vec<u8> {
    synth
        .performance
        .voices
        .iter()
        .filter(|voice| voice.gate)
        .map(|voice| voice.key)
        .collect()
}

fn sounding(synth: &Rf8Processor) -> Vec<u8> {
    let mut notes = gates_in_order(synth);
    notes.sort_unstable();
    notes
}

#[test]
fn solo_returns_to_the_lowest_held_key_in_each_section() {
    for mode in 0..3 {
        let mut synth = instrument(mode, 0);
        press(&mut synth, 64);
        let age = synth.performance.voices[0].age;
        press(&mut synth, 67);
        assert_eq!(synth.performance.voices[0].age, age);
        press(&mut synth, 52);
        press(&mut synth, 40);
        assert_eq!(
            sounding(&synth),
            [vec![40], vec![40, 40], vec![40, 64]][mode as usize]
        );
        event(&mut synth, [176, 64, 127]);
        lift(&mut synth, 40);
        assert!(sounding(&synth).contains(&40));
        event(&mut synth, [176, 64, 0]);
        assert_eq!(
            sounding(&synth),
            [vec![52], vec![52, 52], vec![52, 64]][mode as usize]
        );
        lift(&mut synth, 52);
        lift(&mut synth, 64);
        assert_eq!(sounding(&synth), vec![67; if mode == 1 { 2 } else { 1 }]);
        lift(&mut synth, 67);
        assert!(sounding(&synth).is_empty());
    }
}

#[test]
fn unison_keeps_existing_copies_and_redistributes_on_lift() {
    let mut synth = instrument(0, 1);
    press(&mut synth, 67);
    assert_eq!(sounding(&synth), [67; 8]);
    let first = synth.performance.voices[0].age;
    press(&mut synth, 60);
    assert_eq!(sounding(&synth), [60, 60, 60, 60, 67, 67, 67, 67]);
    press(&mut synth, 64);
    assert_eq!(sounding(&synth), [60, 60, 60, 64, 64, 67, 67, 67]);
    lift(&mut synth, 60);
    assert_eq!(sounding(&synth), [64, 64, 64, 64, 67, 67, 67, 67]);
    lift(&mut synth, 64);
    assert_eq!(sounding(&synth), [67; 8]);
    assert_eq!(synth.performance.voices[0].age, first);
    lift(&mut synth, 67);
    assert!(sounding(&synth).is_empty());
}

#[test]
fn split_latch_and_dual_pairs_survive_live_assignment_changes() {
    let mut synth = instrument(2, 1);
    for key in [53, 47, 65, 62, 69] {
        press(&mut synth, key);
    }
    assert_eq!(sounding(&synth), [47, 47, 53, 53, 62, 65, 65, 69]);
    synth.set_parameter(LOWER_HOLD as u32, 1.);
    lift(&mut synth, 47);
    lift(&mut synth, 62);
    synth.set_parameter(ASSIGN_MODE as u32, 0.);
    assert_eq!(sounding(&synth), [47, 65]);
    synth.set_parameter(LOWER_HOLD as u32, 0.);
    assert_eq!(sounding(&synth), [53, 65]);
    synth.set_parameter(KEY_MODE as u32, 1.);
    for mode in [1., 2., 3., 0.] {
        synth.set_parameter(ASSIGN_MODE as u32, mode);
        let voices = &synth.performance.voices;
        for (upper, lower) in voices[..4].iter().zip(&voices[4..]) {
            assert_eq!(
                (upper.gate, upper.key, upper.age),
                (lower.gate, lower.key, lower.age)
            );
        }
    }
    event(&mut synth, [176, 123, 0]);
    press(&mut synth, 85);
    assert_eq!(sounding(&synth), [85, 85]);
}

#[test]
fn full_pools_reject_extra_keys_and_retire_in_reverse_order() {
    for assignment in 1..=3 {
        for mode in 0..3 {
            let mut synth = instrument(mode, assignment);
            let limit = if mode == 0 { 8 } else { 4 };
            for key in 60..=60 + limit {
                press(&mut synth, key);
            }
            assert!(!sounding(&synth).contains(&(60 + limit)));
            for key in (60..60 + limit).rev() {
                lift(&mut synth, key);
            }
            assert!(sounding(&synth).is_empty());
            if assignment != 1 {
                press(&mut synth, 75);
                press(&mut synth, 73);
                assert_eq!(synth.performance.voices[0].key, 75);
                assert_eq!(synth.performance.voices[1].key, 73);
            }
        }
    }
}

#[test]
fn poly_two_damps_previous_tails_but_preserves_the_last_chord_and_other_part() {
    for assignment in [2, 3] {
        let mut synth = instrument(2, assignment);
        synth.set_parameter(ENVELOPE_TWO_RELEASE as u32, 1.);
        synth.set_parameter(LOWER_ENVELOPE_TWO_RELEASE as u32, 1.);
        let advance = |synth: &mut Rf8Processor| {
            let mut out = [0.; 1024];
            synth.process(&[], &mut out, &[], &[], 1024, 0, 1);
        };
        for key in [48, 60] {
            press(&mut synth, key);
        }
        advance(&mut synth);
        for key in [48, 60] {
            lift(&mut synth, key);
        }
        advance(&mut synth);
        assert!(synth.performance.voices[0].active);
        for key in [62, 65] {
            press(&mut synth, key);
        }
        advance(&mut synth);
        for key in [62, 65] {
            lift(&mut synth, key);
        }
        advance(&mut synth);
        let active = |key| {
            synth
                .performance
                .voices
                .iter()
                .any(|v| v.active && v.key == key)
        };
        assert_eq!(active(60), assignment == 2);
        assert!(active(48) && active(62) && active(65));
    }
}

#[test]
fn arpeggiator_selects_poly_two_once_and_overrides_keep_the_cursor() {
    let mut synth = instrument(0, 0);
    for key in [72, 60] {
        press(&mut synth, key);
    }
    synth.set_parameter(ARP_CLOCK as u32, 1.);
    synth.set_parameter(ARPEGGIATOR_ENABLED as u32, 1.);
    assert_eq!(synth.parameters[ASSIGN_MODE], 3.);
    event(&mut synth, [176, 119, 127]);
    assert_eq!(sounding(&synth), [72]);
    synth.set_parameter(ASSIGN_MODE as u32, 1.);
    assert_eq!(sounding(&synth), [72; 8]);
    event(&mut synth, [176, 119, 0]);
    event(&mut synth, [176, 119, 127]);
    assert_eq!(sounding(&synth), [60; 8]);
    let mut state = [0; 4 + 4 * PARAMETER_COUNT];
    synth.save_state(&mut state).unwrap();
    assert!(synth.load_state(&state));
    assert_eq!(synth.parameters[ASSIGN_MODE], 1.);
}

#[test]
fn state_seventeen_preserves_both_parts_and_derives_assignment() {
    assert_eq!(ASSIGN_MODE, 126);
    assert_eq!(Rf8Processor::default().parameters[ASSIGN_MODE], 2.);
    let mut synth = instrument(2, 0);
    synth.set_parameter(LOWER_FILTER_CUTOFF as u32, 0.29);
    for arp in [0., 1.] {
        synth.set_parameter(ARPEGGIATOR_ENABLED as u32, arp);
        let mut bytes = [0; 4 + 4 * PARAMETER_COUNT];
        synth.save_state(&mut bytes).unwrap();
        assert_eq!(&bytes[..4], b"RF8\x14");
        bytes[3] = 17;
        let restored = patch_state::decode(&bytes[..508]).unwrap();
        assert_eq!(restored[..126], synth.parameters[..126]);
        assert_eq!(restored[ASSIGN_MODE], 2. + arp as f32);
        assert!(patch_state::decode(&bytes).is_none());
        bytes[3] = 18;
        bytes[508..512].copy_from_slice(&1.5f32.to_le_bytes());
        assert!(patch_state::decode(&bytes[..512]).is_none());
    }
}

#[test]
fn assignment_automation_and_midi_are_sample_accurate_across_block_edges() {
    let render = |block: usize| {
        let mut synth = instrument(1, 2);
        let mut audio = [0.; 2048];
        for (i, chunk) in audio.chunks_mut(block).enumerate() {
            let midi: Vec<_> = [
                (0, [144, 72, 96]),
                (90, [144, 67, 90]),
                (291, [144, 52, 99]),
                (419, [128, 52, 0]),
                (741, [128, 67, 0]),
                (970, [144, 60, 93]),
                (1284, [176, 123, 0]),
            ]
            .into_iter()
            .filter(|(at, _)| at / block == i)
            .map(|(at, bytes)| MidiEvent::new((at % block) as u32, bytes, 3).unwrap())
            .collect();
            let edits: Vec<_> = [(194, 0.), (419, 1.), (902, 3.), (1175, 2.)]
                .into_iter()
                .filter(|(at, _)| at / block == i)
                .map(|(at, value)| ParameterEvent {
                    frame: (at % block) as u32,
                    index: ASSIGN_MODE as u32,
                    value,
                })
                .collect();
            synth.process(&[], chunk, &midi, &edits, chunk.len() as u32, 0, 1);
        }
        assert!(sounding(&synth).is_empty());
        assert!(audio.iter().any(|s| s.abs() > 0.001));
        audio
    };
    assert_eq!(render(2048), render(97));
}

#[test]
fn poly_two_skips_held_voices_and_rearticulates_a_latched_note_in_place() {
    for glide in [0., 1.] {
        let mut synth = instrument(0, 3);
        synth.set_parameter(PORTAMENTO_MODE as u32, glide);
        synth.set_parameter(PORTAMENTO_TIME as u32, 0.7);
        for key in [48, 60, 67] {
            press(&mut synth, key);
        }
        lift(&mut synth, 48);
        event(&mut synth, [176, 64, 127]);
        lift(&mut synth, 60);
        let previous = synth.performance.voices[1].age;
        let held = synth.performance.voices[2].age;
        press(&mut synth, 60);
        assert!(synth.performance.voices[1].age > previous);
        assert!(!synth.performance.voices[0].gate);
        press(&mut synth, 53);
        event(&mut synth, [176, 64, 0]);
        assert_eq!(gates_in_order(&synth), [53, 60, 67]);
        assert_eq!(synth.performance.voices[2].age, held);
    }
}

#[test]
fn two_separated_notes_rotate_in_poly_one_and_reuse_in_poly_two() {
    for (mode, expected_slot) in [(2, 1), (3, 0)] {
        let mut synth = instrument(0, mode);
        press(&mut synth, 48);
        lift(&mut synth, 48);
        press(&mut synth, 60);
        let slot = &synth.performance.voices[expected_slot];
        assert!(slot.gate && slot.key == 60);
        assert_eq!(sounding(&synth), [60]);
    }
}
