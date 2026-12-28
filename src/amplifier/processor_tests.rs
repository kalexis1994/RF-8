use super::AmplifierCalibration;
use crate::{Rf8Processor, parameters::*};
use rackforge_plugin_sdk::{MidiEvent, ParameterEvent, Processor};

fn chord() -> Vec<MidiEvent> {
    (48..58)
        .map(|note| MidiEvent::new(0, [0x90, note, 116], 3).unwrap())
        .collect()
}

#[test]
fn previous_programs_recall_full_level_without_tremolo() {
    let mut instrument = Rf8Processor::default();
    for (name, values) in legacy_programs::<47>() {
        let mut previous = b"RF8\x05".to_vec();
        for value in &values[..47] {
            previous.extend(value.to_le_bytes());
        }
        assert!(instrument.set_parameter(VCA_LEVEL as u32, 0.));
        assert!(instrument.set_parameter(VCA_LFO_MODULATION as u32, 3.));
        assert!(instrument.load_state(&previous), "{name}");
        assert_eq!(instrument.parameters, values);
        assert_eq!(&instrument.parameters[47..49], &[1., 0.]);
        let mut state = [0; 4 + 4 * PARAMETER_COUNT];
        assert_eq!(instrument.save_state(&mut state), Some(state.len()));
        state[196..200].copy_from_slice(&1.5f32.to_le_bytes());
        assert!(!instrument.load_state(&state));
        assert_eq!(instrument.parameters, values);
    }
}

#[test]
fn amplifier_calibration_survives_reassignment_and_silence() {
    let profiles = std::array::from_fn(|index| {
        let shift = index as f64 - 3.5;
        AmplifierCalibration::from_trims(23500. + 500. * shift, 0.5 + 0.01 * shift, 30. * shift)
            .unwrap()
    });
    let mut processor = Rf8Processor::default();
    processor.set_amplifier_calibration(profiles);
    assert!(processor.prepare(48000., 4096, 0, 1));
    assert!(processor.load_preset("jp-36"));
    let mut output = [0.; 4096];
    processor.process(&[], &mut output, &chord(), &[], 4096, 0, 1);
    assert!(output.iter().any(|v| v.abs() > 0.001));
    processor.reset();
    processor.set_parameter(VCA_LEVEL as u32, 0.);
    processor.process(&[], &mut output, &chord(), &[], 4096, 0, 1);
    assert_eq!(output, [0.; 4096]);
    for (voice, expected) in processor.performance.voices.iter().zip(profiles) {
        assert_eq!(voice.amplifier.calibration, expected);
    }
}

#[test]
fn level_and_modulation_automation_are_block_independent() {
    let mut processor = Rf8Processor::default();
    let mut single = [0.; 4096];
    let mut split = [0.; 4096];
    let events = [
        ParameterEvent {
            frame: 901,
            index: VCA_LEVEL as u32,
            value: 0.5,
        },
        ParameterEvent {
            frame: 901,
            index: VCA_LFO_MODULATION as u32,
            value: 3.,
        },
    ];
    processor.process(&[], &mut single, &chord(), &events, 4096, 0, 1);
    let mut other = Rf8Processor::default();
    other.process(&[], &mut split[..901], &chord(), &[], 901, 0, 1);
    other.process(
        &[],
        &mut split[901..],
        &[],
        &events.map(|event| ParameterEvent { frame: 0, ..event }),
        3195,
        0,
        1,
    );
    assert_eq!(single, split);
    let mut nominal = Rf8Processor::default();
    nominal.process(&[], &mut split, &chord(), &[], 4096, 0, 1);
    assert_eq!(&single[..901], &split[..901]);
    assert_ne!(&single[901..], &split[901..]);
}
