use super::*;

fn midi_event(frame: u32, data: [u8; 3]) -> MidiEvent {
    MidiEvent::new(frame, data, if data[0] >= 0xf0 { 1 } else { 3 }).unwrap()
}
fn render(processor: &mut Rf8Processor, events: &[MidiEvent]) -> Vec<f32> {
    let mut output = vec![0.; 4096];
    processor.process(&[], &mut output, events, &[], 4096, 0, 1);
    assert!(
        output
            .iter()
            .all(|sample| sample.is_finite() && sample.abs() <= 1.)
    );
    output
}
#[test]
fn state_is_atomic_and_round_trips_every_program() {
    let mut processor = Rf8Processor::default();
    for &(name, values) in built_in_programs() {
        assert!(processor.load_preset(name));
        let mut state_bytes = [0; 4 + PARAMETER_COUNT * 4];
        assert_eq!(
            processor.save_state(&mut state_bytes),
            Some(state_bytes.len())
        );
        processor.set_parameter(OUTPUT_LEVEL as u32, 0.);
        assert!(processor.load_state(&state_bytes));
        assert_eq!(processor.parameters, values);
        state_bytes[4..8].copy_from_slice(&0f32.to_le_bytes());
        state_bytes[8..12].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(!processor.load_state(&state_bytes));
        assert_eq!(processor.parameters, values);
    }
}
#[test]
fn every_patch_sounds_and_stops() {
    for &(name, _) in built_in_programs() {
        for sample_rate_hz in [44100., 48000., 96000.] {
            let mut processor = Rf8Processor::default();
            assert!(processor.prepare(sample_rate_hz, 4096, 0, 1));
            assert!(processor.load_preset(name));
            let output = render(
                &mut processor,
                &[
                    midi_event(7, [0x90, 60, 110]),
                    midi_event(10, [0xfa, 0, 0]),
                    midi_event(13, [0xf8, 0, 0]),
                    midi_event(4000, [0xb0, 120, 0]),
                ],
            );
            assert!(output[..7].iter().chain(&output[4000..]).all(|&x| x == 0.));
            assert!(output.iter().any(|x| x.abs() > 0.0001), "{name}");
        }
    }
}
#[test]
fn eight_voices_and_sustain() {
    let mut processor = Rf8Processor::default();
    let mut events: Vec<_> = (60..69).map(|key| midi_event(0, [0x90, key, 96])).collect();
    events.extend([midi_event(2, [0xb0, 64, 127]), midi_event(4, [0x80, 67, 0])]);
    render(&mut processor, &events);
    assert!(
        processor
            .performance
            .voices
            .iter()
            .all(|voice| voice.gate && voice.key != 68)
    );
    render(&mut processor, &[midi_event(0, [0xb0, 64, 0])]);
    assert_eq!(
        processor
            .performance
            .voices
            .iter()
            .filter(|voice| voice.gate)
            .count(),
        7
    );
}
#[test]
fn midi_clock_matches_cc119() {
    let mut processor = Rf8Processor::default();
    processor.set_parameter(ARPEGGIATOR_ENABLED as u32, 1.);
    let mut events = vec![
        midi_event(13, [0x90, 60, 100]),
        midi_event(31, [0x90, 67, 100]),
    ];
    let mut external = events.clone();
    events.push(midi_event(61, [0xfa, 0, 0]));
    for tick in 0..25 {
        let frame = 173 + 125 * tick;
        events.push(midi_event(frame, [0xf8, 0, 0]));
        if tick % 6 == 0 {
            external.push(midi_event(
                frame,
                [0xb0, 119, if tick % 12 == 0 { 127 } else { 0 }],
            ));
        }
    }
    events.push(midi_event(3400, [0xfc, 0, 0]));
    external.push(midi_event(3400, [0xb0, 119, 0]));
    let actual = render(&mut processor, &events);
    assert!(actual[..173].iter().all(|&x| x == 0.));
    assert!(actual.iter().any(|x| x.abs() > 0.01));
    // Clock selection preserves the running oscillators. Compare both sources
    // from the same initial capacitor charge and oscillator phase.
    let mut external_processor = Rf8Processor::default();
    external_processor.set_parameter(ARPEGGIATOR_ENABLED as u32, 1.);
    external_processor.set_parameter(ARP_CLOCK as u32, 1.);
    assert_eq!(actual, render(&mut external_processor, &external));
}
#[test]
fn automation_applies_at_sample_offset() {
    let mut processor = Rf8Processor::default();
    let mut output = [0.; 1024];
    processor.process(
        &[],
        &mut output,
        &[midi_event(0, [0x90, 69, 90])],
        &[ParameterEvent {
            frame: 333,
            index: OUTPUT_LEVEL as u32,
            value: 0.,
        }],
        1024,
        0,
        1,
    );
    assert!(output[..333].iter().any(|&x| x != 0.));
    assert!(output[333..].iter().all(|&x| x == 0.));
}
#[test]
fn arp_preserves_performance_order_and_release() {
    let mut processor = Rf8Processor::default();
    processor.set_parameter(ARPEGGIATOR_ENABLED as u32, 1.);
    processor.set_parameter(ARP_CLOCK as u32, 1.);
    let mut events = vec![
        midi_event(0, [0x90, 67, 127]),
        midi_event(0, [0x90, 60, 127]),
        midi_event(0, [0x90, 72, 127]),
    ];
    for key in [67, 60, 72, 67] {
        events.push(midi_event(1, [0xb0, 119, 127]));
        render(&mut processor, &events);
        assert!(
            processor
                .performance
                .voices
                .iter()
                .any(|voice| voice.key == key && voice.gate)
        );
        events.clear();
    }
    render(
        &mut processor,
        &[
            midi_event(0, [0x80, 60, 0]),
            midi_event(1, [0xb0, 119, 127]),
        ],
    );
    assert!(
        processor
            .performance
            .voices
            .iter()
            .any(|voice| voice.key == 72 && voice.gate)
    );
}

#[test]
fn clock_events_keep_their_offsets_across_host_blocks() {
    let mut processor = Rf8Processor::default();
    assert!(processor.set_parameter(ARPEGGIATOR_ENABLED as u32, 1.));
    let events = [
        midi_event(0, [0x90, 60, 100]),
        midi_event(127, [0xfa, 0, 0]),
        midi_event(128, [0xf8, 0, 0]),
        midi_event(513, [0xfc, 0, 0]),
    ];
    let expected = render(&mut processor, &events);
    processor.reset();
    let mut actual = [0.; 4096];
    for (block_index, block) in actual.chunks_mut(128).enumerate() {
        let start = block_index as u32 * 128;
        let local_events: Vec<_> = events
            .iter()
            .filter(|event| (start..start + 128).contains(&event.frame))
            .map(|event| midi_event(event.frame - start, event.data))
            .collect();
        processor.process(&[], block, &local_events, &[], 128, 0, 1);
    }
    assert_eq!(actual.as_slice(), expected);
}

#[test]
fn extreme_controls_remain_finite_at_low_sample_rates() {
    let mut processor = Rf8Processor::default();
    assert!(processor.prepare(8000., 4096, 0, 1));
    for (index, value) in MAXIMUM.iter().enumerate() {
        assert_eq!(
            processor.set_parameter(index as u32, *value as f64),
            index != TUNING_PROGRESS
        );
    }
    processor.set_parameter(ARPEGGIATOR_ENABLED as u32, 0.);
    let chord: Vec<_> = (120..128)
        .map(|key| midi_event(0, [0x90, key, 127]))
        .collect();
    render(&mut processor, &chord);
    for _ in 0..12 {
        render(&mut processor, &[]);
    }
}

#[test]
fn legacy_state_restores_existing_controls_and_defaults_new_ones() {
    let mut processor = Rf8Processor::default();
    let defaults = PANEL_DEFAULTS;
    for &(_, values) in FACTORY_PROGRAMS {
        let mut legacy = b"RF8\x01".to_vec();
        for value in &values[..36] {
            legacy.extend(value.to_le_bytes());
        }
        processor.set_parameter(MASTER_TUNE_HZ as u32, 442.);
        assert!(processor.load_state(&legacy));
        assert_eq!(&processor.parameters[..36], &values[..36]);
        assert_eq!(
            &processor.parameters[36..LOWER_OSCILLATOR_ONE_WAVEFORM],
            &defaults[36..LOWER_OSCILLATOR_ONE_WAVEFORM]
        );
        for &(upper, lower) in PART_BINDINGS {
            assert_eq!(processor.parameters[lower], processor.parameters[upper]);
        }
        legacy[3] = 2;
        assert!(!processor.load_state(&legacy));
    }
}

#[test]
fn calibration_follows_physical_voices_across_host_resets_and_reassignment() {
    let mut processor = Rf8Processor::default();
    let profiles = std::array::from_fn(|voice| {
        std::array::from_fn(|oscillator| {
            let index = (voice * 2 + oscillator) as f64;
            OscillatorCalibration::from_errors_cents(20. - index, index - 30.)
                .unwrap()
                .with_post_tune_response(index - 7.5, 0.65 + index * 0.02)
                .unwrap()
        })
    });
    processor.set_oscillator_calibration(profiles);
    processor.prepare(48000., 4096, 0, 1);
    assert!(processor.load_preset("jp-81"));
    let notes: Vec<_> = (48..60)
        .map(|key| midi_event(0, [0x90, key, 100]))
        .collect();
    let mut nominal = Rf8Processor::default();
    assert!(nominal.load_preset("jp-81"));
    let received = render(&mut processor, &notes);
    assert_ne!(received, render(&mut nominal, &notes));
    render(&mut processor, &[midi_event(0, [0xb0, 120, 0])]);
    for (voice, expected) in processor.performance.voices.iter().zip(profiles) {
        assert_eq!(voice.oscillators.calibration, expected);
    }
}

#[test]
fn saved_low_override_and_previous_vibrato_depth_survive_recall() {
    let mut processor = Rf8Processor::default();
    processor.set_parameter(LOW_BASE_HZ as u32, 2.);
    processor.set_parameter(VIBRATO_DEPTH as u32, 1.);
    let mut bytes = b"RF8\x02".to_vec();
    for value in &processor.parameters[..42] {
        bytes.extend(value.to_le_bytes());
    }
    assert!(processor.load_preset("jp-36"));
    assert!(processor.load_state(&bytes));
    assert_eq!(processor.parameters[LOW_BASE_HZ], 2.);
    assert_eq!(processor.parameters[VIBRATO_DEPTH], 1.);
    assert_eq!(&processor.parameters[42..47], &[0.; 5]);
    bytes[3] = 3;
    assert!(!processor.load_state(&bytes));
}

#[test]
fn thermal_and_flyback_controls_survive_recall_and_block_splits() {
    let mut first = Rf8Processor::default();
    assert!(first.load_preset("jp-14"));
    for (index, value) in [
        (THERMAL_RISE_CELSIUS, 10.),
        (TUNING_SPREAD_CENTS, 3.),
        (FLYBACK_MICROSECONDS, 0.77),
        (VCF_SPREAD, 0.72),
        (VCA_LEVEL, 0.85),
        (VCA_LFO_MODULATION, 3.),
    ] {
        assert!(first.set_parameter(index as u32, value));
    }
    let mut bytes = [0; 4 + PARAMETER_COUNT * 4];
    assert_eq!(first.save_state(&mut bytes), Some(bytes.len()));
    assert_eq!(&bytes[..4], b"RF8\x14");
    let mut second = Rf8Processor::default();
    assert!(second.load_state(&bytes));
    assert_eq!(second.parameters, first.parameters);

    let notes: Vec<_> = (67..75).map(|key| midi_event(0, [0x90, key, 96])).collect();
    let mut expected = [0.; 4096];
    let mut actual = [0.; 4096];
    let automate = |frame| ParameterEvent {
        frame,
        index: FLYBACK_MICROSECONDS as u32,
        value: 1.15,
    };
    first.process(&[], &mut expected, &notes, &[automate(127)], 4096, 0, 1);
    second.process(&[], &mut actual[..127], &notes, &[], 127, 0, 1);
    second.process(
        &[],
        &mut actual[127..],
        &[],
        &[automate(0)],
        4096 - 127,
        0,
        1,
    );
    assert_eq!(expected, actual);
    let mut neutral = Rf8Processor::default();
    assert!(neutral.load_preset("jp-14"));
    assert_ne!(actual.as_slice(), render(&mut neutral, &notes));
}

#[test]
fn filter_profiles_follow_physical_voices_across_resets() {
    let mut instrument = Rf8Processor::default();
    let profiles = std::array::from_fn(|index| {
        let delta = index as f64 - 3.5;
        FilterCalibration::from_service_trims(delta, 1. + delta * 0.001, 3.8 + delta * 0.01)
            .unwrap()
            .with_ir3109_transfer([1.; 4], [delta * 0.001; 4])
            .unwrap()
            .with_capacitances_pf(680. + delta, [240. + delta, 239., 241., 240.])
            .unwrap()
    });
    instrument.set_filter_calibration(profiles);
    assert!(instrument.prepare(48000., 4096, 0, 1));
    assert!(instrument.load_preset("jp-14"));
    let events: Vec<_> = (54..66)
        .map(|key| midi_event(0, [0x90, key, 110]))
        .collect();
    let mut nominal = Rf8Processor::default();
    assert!(nominal.load_preset("jp-14"));
    assert_ne!(
        render(&mut instrument, &events),
        render(&mut nominal, &events)
    );
    render(&mut instrument, &[midi_event(0, [0xb0, 120, 0])]);
    for (voice, profile) in instrument.performance.voices.iter().zip(profiles) {
        assert_eq!(voice.filter.calibration, profile);
    }
}

#[test]
fn previous_filter_states_restore_late_calibration_and_early_recall_is_exact() {
    let mut instrument = Rf8Processor::default();
    let note = [midi_event(0, [0x90, 53, 112])];
    instrument.parameters = PANEL_DEFAULTS;
    instrument.reset();
    let mut previous = b"RF8\x03".to_vec();
    for value in &instrument.parameters[..45] {
        previous.extend(value.to_le_bytes());
    }
    let late = render(&mut instrument, &note);
    assert!(instrument.set_parameter(VCF_CALIBRATION as u32, 1.));
    let mut state = [0; 4 + 4 * PARAMETER_COUNT];
    assert_eq!(instrument.save_state(&mut state), Some(state.len()));
    assert!(instrument.load_state(&previous));
    assert_eq!(instrument.parameters[VCF_CALIBRATION], 0.);
    assert_eq!(render(&mut instrument, &note), late);
    assert!(instrument.load_state(&state));
    assert_eq!(instrument.parameters[VCF_CALIBRATION], 1.);
    assert_ne!(render(&mut instrument, &note), late);
    let mut fourth = state[..188].to_vec();
    fourth[3] = 4;
    assert!(instrument.set_parameter(VCF_SPREAD as u32, 1.));
    assert!(instrument.load_state(&fourth));
    assert_eq!(instrument.parameters[VCF_CALIBRATION], 1.);
    assert_eq!(instrument.parameters[VCF_SPREAD], 0.);
    state[184..188].copy_from_slice(&0.5_f32.to_le_bytes());
    assert!(!instrument.load_state(&state));
    assert_eq!(instrument.parameters[VCF_CALIBRATION], 1.);
    previous[3] = 4;
    assert!(!instrument.load_state(&previous));
}

#[test]
fn factory_bank_keeps_panel_numbers_and_interval_programs() {
    assert_eq!(FACTORY_PROGRAMS.len(), 64);
    for (index, &(name, settings)) in FACTORY_PROGRAMS.iter().enumerate() {
        assert_eq!(name, format!("jp-{}{}", index / 8 + 1, index % 8 + 1));
        assert_eq!(settings[CONTROL_PATH], 1.);
        assert_eq!(settings[ARPEGGIATOR_ENABLED], 0.);
        assert!(
            FACTORY_PROGRAMS[..index]
                .iter()
                .all(|(_, values)| *values != settings)
        );
    }
    let mut synth = Rf8Processor::default();
    assert_eq!(synth.parameters, FACTORY_PROGRAMS[0].1);
    assert_eq!(synth.parameters[OSCILLATOR_SYNC], 1.);
    assert_eq!(synth.parameters[ENVELOPE_ONE_POLARITY], 1.);
    assert!(synth.load_preset("jp-31"));
    assert_eq!(synth.parameters[OSCILLATOR_ONE_OCTAVE], -1.);
    assert_eq!(synth.parameters[OSCILLATOR_TWO_SEMITONES], -12.);
    for (id, interval) in [
        ("jp-71", 7.),
        ("jp-72", 7.),
        ("jp-73", 5.),
        ("jp-74", -5.),
        ("jp-75", 7.),
    ] {
        assert!(synth.load_preset(id));
        let params = synth.parameters;
        assert_eq!(
            params[OSCILLATOR_TWO_SEMITONES] - 12. * params[OSCILLATOR_ONE_OCTAVE],
            interval
        );
    }
    assert!(!synth.load_preset("jp-19"));
    assert!(!synth.load_preset("jp-89"));
}

#[test]
fn panel_and_midi_gestures_share_destinations_at_the_same_sample() {
    let render = |panel: bool, filter: bool, bend_enabled: bool| {
        let mut processor = Rf8Processor::default();
        processor.set_parameter(BEND_VCF_DEPTH as u32, 0.5);
        processor.set_parameter(BEND_VCF as u32, f64::from(filter && bend_enabled));
        processor.set_parameter(BEND_VCO_ONE as u32, f64::from(!filter && bend_enabled));
        processor.set_parameter(BEND_VCO_TWO as u32, f64::from(!filter && bend_enabled));
        let mut events = vec![midi_event(0, [0x90, 60, 112])];
        let mut automation = vec![];
        if panel {
            for (frame, index, value) in [
                (243, BENDER_POSITION, 0.5),
                (786, PAD_PRESS, 1.),
                (1699, BENDER_POSITION, 0.),
                (1801, PAD_PRESS, 0.),
            ] {
                automation.push(ParameterEvent {
                    frame,
                    index: index as u32,
                    value,
                });
            }
        } else {
            events.extend([
                midi_event(243, [0xe0, 0, 96]),
                midi_event(786, [0xb0, 80, 127]),
                midi_event(1699, [0xe0, 0, 64]),
                midi_event(1801, [0xb0, 80, 0]),
            ]);
        }
        let mut output = vec![0.; 2048];
        processor.process(&[], &mut output, &events, &automation, 2048, 0, 1);
        output
    };
    let rest = render(true, false, false);
    for filter in [false, true] {
        let panel = render(true, filter, true);
        assert_eq!(panel, render(false, filter, true));
        assert_eq!(&panel[..243], &rest[..243]);
        assert!(
            panel[243..]
                .iter()
                .zip(&rest[243..])
                .any(|(a, b)| (a - b).abs() > 1e-6)
        );
    }
}
