use super::*;
use crate::Rf8Processor;
use rackforge_plugin_sdk::{MidiEvent, ParameterEvent, Processor};

#[test]
fn v12_recall_keeps_all_earlier_controls_and_rejects_bad_loads_atomically() {
    for (id, expected) in legacy_programs::<61>() {
        let mut old = b"RF8\x0c".to_vec();
        for value in &expected[..61] {
            old.extend(value.to_le_bytes());
        }
        let mut synth = Rf8Processor::default();
        assert!(synth.set_parameter(OUTPUT_JACK as u32, 2.));
        assert!(synth.load_state(&old), "{id}");
        assert_eq!(synth.parameters, expected);
        assert_eq!(&synth.parameters[61..67], &[0., 0., 1., 10., 600., 8.]);
        let mut state = [0; 4 + 4 * PARAMETER_COUNT];
        assert_eq!(synth.save_state(&mut state), Some(state.len()));
        assert_eq!(&state[..4], b"RF8\x13");
        assert_eq!(&state[4..248], &old[4..]);
        assert!(!synth.load_state(&state[..248]));
        for i in OUTPUT_JACK..PARAMETER_COUNT {
            for invalid in [
                f32::NAN,
                f32::INFINITY,
                MINIMUM[i] - 1.,
                if STEP[i] == 1. {
                    MINIMUM[i] + 0.5
                } else {
                    f32::NEG_INFINITY
                },
                MAXIMUM[i] + 1.,
            ] {
                let mut bad = state;
                bad[4 + 4 * i..8 + 4 * i].copy_from_slice(&invalid.to_le_bytes());
                assert!(!synth.load_state(&bad));
                assert_eq!(synth.parameters, expected);
            }
        }
    }
}

fn render(jack: u32, edit: Option<u32>, split: bool) -> Vec<f32> {
    let mut synth = Rf8Processor::default();
    assert!(synth.prepare(48000., 2048, 0, 2));
    assert!(synth.set_parameter(OUTPUT_JACK as u32, jack.into()));
    let notes: Vec<_> = (60..68)
        .map(|key| MidiEvent::new(0, [144, key, 100], 3).unwrap())
        .collect();
    let mut audio = vec![0.; 4096];
    let start = if split { 733 } else { 0 };
    if split {
        synth.process(&[], &mut audio[..1466], &notes, &[], 733, 0, 2);
    }
    let change = edit.map(|value| ParameterEvent {
        frame: 733 - start,
        index: OUTPUT_JACK as u32,
        value: value.into(),
    });
    synth.process(
        &[],
        &mut audio[2 * start as usize..],
        if split { &[] } else { &notes },
        change.as_slice(),
        2048 - start,
        0,
        2,
    );
    assert!(
        audio
            .as_chunks::<2>()
            .0
            .iter()
            .all(|pair| pair[0] == pair[1] && pair[0].abs() < 1.)
    );
    assert!(audio.iter().any(|v| v.abs() > 1e-5));
    audio
}

#[test]
fn switching_jacks_preserves_live_capacitor_and_decimator_history() {
    let mix = render(0, None, false);
    for jack in 1..4 {
        let steady = render(jack, None, false);
        let switched = render(0, Some(jack), false);
        assert_ne!(steady, mix);
        assert_eq!(switched, render(0, Some(jack), true));
        assert_eq!(switched[..1466], mix[..1466]);
        assert_eq!(switched[1466..], steady[1466..]);
    }
}
