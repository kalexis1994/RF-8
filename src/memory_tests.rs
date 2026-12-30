use super::*;
use rackforge_program_api::{PreparedProgram, ProgramEditRequest};

#[test]
fn v15_defaults_and_new_programs_never_recall_live_gestures() {
    let mut processor = Rf8Processor::default();
    let mut old = b"RF8\x0f".to_vec();
    for value in &processor.parameters[..69] {
        old.extend(value.to_le_bytes());
    }
    assert!(processor.load_state(&old));
    assert_eq!(processor.parameters[BEND_VCO_DEPTH], 2.);
    assert_eq!(processor.parameters[BEND_VCO_ONE], 1.);
    assert_eq!(processor.parameters[BEND_VCO_TWO], 1.);
    processor.set_parameter(BENDER_POSITION as u32, -0.75);
    processor.set_parameter(PAD_PRESS as u32, 1.);
    processor.set_parameter(PAD_HOLD as u32, 1.);
    let mut saved = [0; 4 + 4 * PARAMETER_COUNT];
    processor.save_state(&mut saved).unwrap();
    assert!(processor.load_state(&saved));
    assert_eq!(processor.parameters[BENDER_POSITION], 0.);
    assert_eq!(processor.parameters[PAD_PRESS], 0.);
    assert_eq!(processor.parameters[PAD_HOLD], 1.);
}

#[test]
fn sound_sets_are_distinct_and_copy_into_user_memory() {
    let mut instrument = Rf8Processor::default();
    let mut buffer = vec![0; 65536];
    assert_eq!(SOUND_SET_PROGRAMS.len(), 32);
    for (index, &(id, voice)) in SOUND_SET_PROGRAMS.iter().enumerate() {
        let address = FACTORY_PROGRAMS.len() + index;
        assert_eq!(voice[UPPER_PROGRAM], address as f32);
        assert_eq!(voice[LOWER_PROGRAM], address as f32);
        assert_eq!(voice[CONTROL_PATH], 1.);
        assert_eq!(voice[ARPEGGIATOR_ENABLED], f32::from(id == "modern-04"));
        for (_, previous) in built_in_programs().take(address) {
            assert!(
                PART_BINDINGS
                    .iter()
                    .any(|&(lane, _)| voice[lane] != previous[lane]),
                "{id}"
            );
        }
        let request = ProgramEditRequest::new(Some(id.to_owned()));
        let n = instrument
            .begin_program_edit(&serde_json::to_vec(&request).unwrap(), &mut buffer)
            .unwrap();
        let draft: PreparedProgram = serde_json::from_slice(&buffer[..n]).unwrap();
        assert!(instrument.install_program(&buffer[..n]));
        assert!(instrument.load_preset(&draft.preview_sound_id));
        assert_eq!(instrument.parameters, voice);
    }
    for id in [
        "radio-00",
        "screen-09",
        "workshop-11",
        "modern-09",
        "user-01",
    ] {
        assert!(!instrument.load_preset(id));
    }
}

#[test]
fn jp_pwm_brass_uses_the_envelope_for_both_pulse_width_and_the_third_filter_stage() {
    let render = |disable: Option<usize>| {
        let mut synth = Rf8Processor::default();
        assert!(synth.load_preset("modern-03"));
        assert_eq!(synth.parameters[UPPER_PROGRAM], 90.);
        assert_eq!(synth.parameters[FILTER_SLOPE], 2.);
        assert_eq!(synth.parameters[FILTER_ENVELOPE_SOURCE], 0.);
        assert_eq!(synth.parameters[PWM_SOURCE], 2.);
        if let Some(parameter) = disable {
            assert!(synth.set_parameter(parameter as u32, 0.));
        }
        let note = MidiEvent::new(0, [144, 60, 96], 3).unwrap();
        let mut output = [0.; 4096];
        synth.process(&[], &mut output, &[note], &[], 4096, 0, 1);
        output
    };
    let original = render(None);
    assert!(original.iter().all(|v| v.is_finite() && v.abs() < 1.));
    for parameter in [PULSE_WIDTH_MODULATION, FILTER_ENVELOPE_DEPTH, FILTER_SLOPE] {
        let changed = render(Some(parameter));
        assert!(
            original
                .iter()
                .zip(changed)
                .any(|(a, b)| (a - b).abs() > 0.001)
        );
    }
}

#[test]
fn write_replace_reinstall_and_reject_malformed_programs() {
    let mut instrument = Rf8Processor::default();
    let mut buffer = vec![0; 65536];
    let mut restored = Rf8Processor::default();
    for (target, depth) in [(None, 7.), (Some("custom.user-01".to_owned()), 11.)] {
        instrument.set_parameter(BEND_VCO_DEPTH as u32, depth);
        let request = serde_json::to_vec(&ProgramEditRequest::new(target)).unwrap();
        let n = instrument
            .begin_program_edit(&request, &mut buffer)
            .unwrap();
        let mut draft: PreparedProgram = serde_json::from_slice(&buffer[..n]).unwrap();
        assert_eq!(draft.preview_sound_id, "custom.user-01");
        draft.document.name = "Glass".to_owned();
        let bytes = serde_json::to_vec(&draft.document).unwrap();
        assert!(
            instrument
                .program_editor_view(&bytes, &mut buffer)
                .is_some()
        );
        let n = instrument
            .prepare_program_save(&bytes, &mut buffer)
            .unwrap();
        assert!(instrument.install_program(&buffer[..n]));
        assert!(restored.preview_program(&buffer[..n]));
        assert_eq!(restored.parameters[BEND_VCO_DEPTH], depth as f32);
        assert!(restored.install_program(&buffer[..n]));
        assert!(restored.load_preset("jp-11"));
        assert_eq!(restored.parameters[BEND_VCO_DEPTH], 2.);
        assert!(restored.load_preset("custom.user-01"));
        assert_eq!(restored.parameters[BEND_VCO_DEPTH], depth as f32);
        draft.storage_path = "programs/different.json".into();
        assert!(!restored.install_program(&serde_json::to_vec(&draft).unwrap()));
        draft.document.payload["state"][0] = 0.into();
        assert!(
            restored
                .prepare_program_save(&serde_json::to_vec(&draft.document).unwrap(), &mut buffer)
                .is_none()
        );
    }
    let n = restored.write_program_catalog(&mut buffer).unwrap();
    let catalog: serde_json::Value = serde_json::from_slice(&buffer[..n]).unwrap();
    let programs = catalog["presets"].as_array().unwrap();
    assert_eq!(programs.len(), built_in_programs().count() + 1);
    assert_eq!(programs.last().unwrap()["name"], "Glass");
    assert!(!restored.load_preset("custom.user-00"));
}
