use super::*;
use crate::Rf8Processor;
use rackforge_plugin_sdk::{MidiEvent, ParameterEvent, Processor};

#[test]
fn v14_migrates_to_direct_and_current_state_keeps_unquantized_host_values() {
    let mut synth = Rf8Processor::default();
    for &(_, settings) in FACTORY_PROGRAMS {
        let mut old = b"RF8\x0e".to_vec();
        for value in &settings[..68] {
            old.extend(value.to_le_bytes());
        }
        assert!(synth.load_state(&old));
        assert_eq!(synth.parameters[CONTROL_PATH], 0.);
        for mode in [1., 2.] {
            assert!(synth.set_parameter(CONTROL_PATH as u32, mode));
            assert!(synth.set_parameter(FILTER_CUTOFF as u32, 0.4321));
            let mut state = [0; 4 + PARAMETER_COUNT * 4];
            assert_eq!(synth.save_state(&mut state), Some(state.len()));
            assert_eq!(&state[..4], b"RF8\x10");
            assert!(synth.load_state(&state));
            assert_eq!(synth.parameters[FILTER_CUTOFF], 0.4321);
            assert_ne!(synth.controllers[0].settings[FILTER_CUTOFF], 0.4321);
            assert_eq!(synth.parameters[CONTROL_PATH], mode as f32);
            assert!(!synth.load_state(&state[..276]));
        }
    }
}

#[test]
fn separate_module_clocks_and_physical_profiles_survive_reset() {
    let mut synth = Rf8Processor::default();
    let slow = ScanCalibration::from_measurements(320., 40., 180., 1., 0., 0.).unwrap();
    let pitch = ScanCalibration::from_measurements(80., 64., 180., 1., 1000., 0.).unwrap();
    synth.set_scan_calibration([ScanCalibration::module(), slow], pitch);
    assert!(synth.prepare(100000., 4096, 0, 1));
    synth.set_parameter(CONTROL_PATH as u32, 1.);
    synth.set_parameter(FILTER_CUTOFF as u32, 0.);
    let mut out = [0.; 150];
    synth.process(
        &[],
        &mut out,
        &[],
        &[ParameterEvent {
            frame: 1,
            index: FILTER_CUTOFF as u32,
            value: 1.,
        }],
        150,
        0,
        1,
    );
    assert!(synth.controllers[0].settings[FILTER_CUTOFF] > 0.96);
    assert_eq!(synth.controllers[1].settings[FILTER_CUTOFF], 0.);
    let v = synth.performance.voices[0].oscillators.held_pitch.unwrap();
    assert!(v[0] != v[1]);
    synth.process(&[], &mut out, &[], &[], 150, 0, 1);
    assert!(synth.controllers[1].settings[FILTER_CUTOFF] > 0.96);
    assert_eq!(out, [0.; 150]);
}

fn render(hz: f64, mode: f64, split: bool) -> Vec<f32> {
    let mut synth = Rf8Processor::default();
    assert!(synth.prepare(hz, 4096, 0, 1));
    assert!(synth.load_preset("jp-36"));
    assert!(synth.set_parameter(CONTROL_PATH as u32, mode));
    let mut output = vec![0.; 4096];
    let notes: Vec<_> = (0..8)
        .map(|key| MidiEvent::new(73 + key * 11, [144, 60 + key as u8, 99], 3).unwrap())
        .collect();
    let edits: Vec<_> = ROUTES
        .iter()
        .enumerate()
        .map(|(n, &index)| ParameterEvent {
            frame: 91 + n as u32 * 13,
            index: index as u32,
            value: (0.7 * MAXIMUM[index]) as f64,
        })
        .collect();
    if !split {
        synth.process(&[], &mut output, &notes, &edits, 4096, 0, 1);
    } else {
        for (n, block) in output.chunks_mut(71).enumerate() {
            let start = (n * 71) as u32;
            let size = block.len() as u32;
            let inside = start..start + size;
            let midi: Vec<_> = notes
                .iter()
                .filter(|e| inside.contains(&e.frame))
                .map(|e| MidiEvent::new(e.frame - start, e.data, e.length).unwrap())
                .collect();
            let automation: Vec<_> = edits
                .iter()
                .filter(|e| inside.contains(&e.frame))
                .map(|e| ParameterEvent {
                    frame: e.frame - start,
                    index: e.index,
                    value: e.value,
                })
                .collect();
            synth.process(&[], block, &midi, &automation, size, 0, 1);
        }
    }
    assert!(output.iter().all(|v| v.is_finite() && v.abs() <= 1.));
    assert!(output.iter().any(|v| v.abs() > 1e-7));
    output
}

#[test]
fn audio_and_automation_are_independent_of_block_boundaries() {
    for hz in [8000., 44100., 48000., 96000., 384000.] {
        let mut previous = render(hz, 0., false);
        for mode in [1., 2.] {
            let result = render(hz, mode, false);
            assert_eq!(result, render(hz, mode, true));
            assert_ne!(result, previous);
            previous = result;
        }
    }
}
