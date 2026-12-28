use super::*;
use crate::Rf8Processor;
use rackforge_plugin_sdk::{MidiEvent, ParameterEvent, Processor};

#[test]
fn previous_patches_keep_balance_and_recall_the_revised_mixer() {
    let mut instrument = Rf8Processor::default();
    for (_, values) in legacy_programs::<60>() {
        let mut previous = b"RF8\x0b".to_vec();
        for value in &values[..60] {
            previous.extend(value.to_le_bytes());
        }
        assert!(instrument.set_parameter(MIXER_BOARD as u32, 1.));
        assert!(instrument.load_state(&previous));
        assert_eq!(instrument.parameters, values);
        assert_eq!(values[MIXER_BOARD], 0.);
        assert!(instrument.set_parameter(MIXER_BOARD as u32, 2.));
        let mut state = [0; 4 + 4 * PARAMETER_COUNT];
        assert_eq!(instrument.save_state(&mut state), Some(state.len()));
        assert_eq!(&state[..4], b"RF8\x11");
        assert_eq!(&state[4..244], &previous[4..]);
        let mut other = Rf8Processor::default();
        assert!(other.load_state(&state));
        assert_eq!(instrument.parameters, other.parameters);
        assert!(!other.load_state(&state[..244]));
        for invalid in [f32::NAN, -1., 1.5, 3.] {
            state[244..248].copy_from_slice(&invalid.to_le_bytes());
            assert!(!other.load_state(&state));
            assert_eq!(other.parameters, instrument.parameters);
        }
    }
}

#[test]
fn balance_automation_preserves_c15_and_c43_across_block_boundaries() {
    let prepare = || {
        let mut synth = Rf8Processor::default();
        assert!(synth.prepare(44100., 4096, 0, 1));
        for (index, value) in [
            (OSCILLATOR_MIX, 0.),
            (CROSS_MODULATION, 0.4),
            (OSCILLATOR_SYNC, 1.),
            (OSCILLATOR_TWO_WAVEFORM, 2.),
        ] {
            assert!(synth.set_parameter(index as u32, value));
        }
        synth
    };
    let notes: Vec<_> = (60..68)
        .map(|key| MidiEvent::new(0, [144, key, 100], 3).unwrap())
        .collect();
    let edit = |frame| ParameterEvent {
        frame,
        index: OSCILLATOR_MIX as u32,
        value: 1.,
    };
    let mut full = [0.; 2048];
    let mut split = [0.; 2048];
    let mut steady = [0.; 2048];
    prepare().process(&[], &mut full, &notes, &[edit(531)], 2048, 0, 1);
    prepare().process(&[], &mut steady, &notes, &[], 2048, 0, 1);
    let mut synth = prepare();
    synth.process(&[], &mut split[..531], &notes, &[], 531, 0, 1);
    synth.process(&[], &mut split[531..], &[], &[edit(0)], 1517, 0, 1);
    assert!(full == split);
    assert_eq!(full[..531], steady[..531]);
    assert!(full[1000..] != steady[1000..]);
    assert!(
        full.iter()
            .all(|sample| sample.is_finite() && sample.abs() < 1.)
    );
}

#[test]
fn trim_profiles_survive_reset_and_only_affect_their_physical_voice() {
    let nominal = MixerCalibration::default();
    for value in [f64::NAN, f64::INFINITY, -10000., 10001.] {
        assert!(nominal.with_trim_ohms(value, 0.).is_none());
        assert!(nominal.with_trim_ohms(0., value).is_none());
        assert!(nominal.with_offsets_microvolts(value, 0.).is_none());
        assert!(nominal.with_offsets_microvolts(0., value).is_none());
    }
    let render = |count: u8, trim| {
        let mut profiles = [nominal; 8];
        profiles[4] = trim;
        let mut synth = Rf8Processor::default();
        synth.set_mixer_calibration(profiles);
        assert!(synth.prepare(48000., 1024, 0, 1));
        assert!(synth.load_preset("jp-36"));
        synth.reset();
        assert_eq!(
            synth
                .performance
                .voices
                .each_ref()
                .map(|v| v.mixer.calibration),
            profiles
        );
        let notes: Vec<_> = (60..60 + count)
            .map(|key| MidiEvent::new(0, [144, key, 100], 3).unwrap())
            .collect();
        let mut buffer = [0.; 1024];
        synth.process(&[], &mut buffer, &notes, &[], 1024, 0, 1);
        buffer
    };
    let trim = nominal
        .with_trim_ohms(8000., 4000.)
        .unwrap()
        .with_offsets_microvolts(250., -30.)
        .unwrap();
    assert!(render(4, trim) == render(4, nominal));
    assert!(render(5, trim) != render(5, nominal));
}
