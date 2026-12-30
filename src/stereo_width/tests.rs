use super::*;
use crate::{MidiEvent, Processor, Rf8Processor, patch_state};

#[test]
fn only_modern_jupiter_uses_width_and_older_sessions_load_dry() {
    let mut synth = Rf8Processor::default();
    let mut state = [0; 4 + 4 * PARAMETER_COUNT];
    for &(id, patch) in built_in_programs() {
        assert_eq!(patch[STEREO_WIDTH] > 0., id.starts_with("modern-"));
    }
    assert!(synth.load_preset("modern-01"));
    assert!(synth.set_parameter(STEREO_WIDTH as u32, 0.37));
    synth.save_state(&mut state).unwrap();
    assert_eq!((COMPUTUNE, TUNING_PROGRESS, STEREO_WIDTH), (127, 128, 129));
    assert_eq!(patch_state::decode(&state).unwrap()[STEREO_WIDTH], 0.37);
    let mut previous = state[..512].to_vec();
    previous[3] = 18;
    assert!(synth.load_state(&previous));
    assert_eq!(synth.parameters[STEREO_WIDTH], 0.);
    assert_eq!(
        &synth.parameters[..127],
        &patch_state::decode(&state).unwrap()[..127]
    );
    state[512] = 1;
    assert!(!synth.load_state(&state));
    assert!(!synth.set_parameter(TUNING_PROGRESS as u32, 0.5));
}

#[test]
fn side_signal_cancels_in_mono_and_never_overloads_either_channel() {
    for rate in [8000., 44100., 48000., 96000., 384000.] {
        let mut stage = StereoWidth::new(rate);
        let mut active = false;
        for i in 0..(rate as usize / 8) {
            let mid = (TAU * 330. * i as f32 / rate).sin();
            let [left, right] = stage.process(mid, 1., 0.6);
            assert!(left.abs() <= 1. && right.abs() <= 1.);
            assert!((0.5 * (left + right) - mid).abs() < 1e-6);
            active |= (left - right).abs() > 0.05;
        }
        assert!(active);
        for _ in 0..rate as usize / 10 {
            stage.process(0., 0., 0.);
        }
        assert_eq!(stage.process(0.25, 0., 0.), [0.25; 2]);
        assert_eq!(stage.valid, 0);
    }
}

#[test]
fn direct_jacks_mute_and_tuning_do_not_leak_the_mix_history() {
    for (jack, volume, tuning) in [
        (1., 1., false),
        (2., 1., false),
        (3., 1., false),
        (0., 0., false),
        (0., 1., true),
    ] {
        let mut settings = PANEL_DEFAULTS;
        settings[STEREO_WIDTH] = 1.;
        let mut stage = StereoWidth::new(48000.);
        stage.process(1., 1., 0.7);
        settings[OUTPUT_JACK] = jack;
        settings[OUTPUT_LEVEL] = volume;
        let direct = [0.12, -0.3];
        assert_eq!(stage.route(direct, &settings, tuning), direct);
        for _ in 0..1400 {
            assert_eq!(stage.process(0., 1., 0.7), [0.; 2]);
        }
    }
}

#[test]
fn mix_is_repeatable_across_blocks_and_all_sound_off_flushes_both_sides() {
    let render = |block, channels| {
        let mut synth = Rf8Processor::default();
        assert!(synth.prepare(48000., block, 0, channels));
        assert!(synth.load_preset("modern-01"));
        let mut audio = vec![0.; 4800 * channels as usize];
        for (i, chunk) in audio.chunks_mut((block * channels) as usize).enumerate() {
            let frames = chunk.len() as u32 / channels;
            let start = i as u32 * block;
            let events: Vec<_> = [(0, [144, 60, 96]), (3201, [176, 120, 0])]
                .into_iter()
                .filter(|(at, _)| (start..start + frames).contains(at))
                .map(|(at, data)| MidiEvent::new(at - start, data, 3).unwrap())
                .collect();
            synth.process(&[], chunk, &events, &[], frames, 0, channels);
        }
        audio
    };
    let stereo = render(4096, 2);
    assert_eq!(stereo, render(97, 2));
    assert!(stereo[2 * 3201..].iter().all(|x| *x == 0.));
    assert!(
        stereo
            .as_chunks::<2>()
            .0
            .iter()
            .any(|x| (x[0] - x[1]).abs() > 0.01)
    );
    for (pair, mono) in stereo.as_chunks::<2>().0.iter().zip(render(128, 1)) {
        assert!((0.5 * (pair[0] + pair[1]) - mono).abs() < 1e-6);
    }
}

#[test]
fn echo_is_opt_in_and_v19_preserves_width_without_echo() {
    for &(id, patch) in built_in_programs() {
        assert_eq!(patch[STEREO_ECHO] > 0., id == "modern-01");
    }
    let mut synth = Rf8Processor::default();
    assert!(synth.load_preset("modern-01"));
    assert_eq!(STEREO_ECHO, 130);
    assert!(!synth.set_parameter(STEREO_ECHO as u32, f64::NAN));
    assert!(synth.set_parameter(STEREO_ECHO as u32, 0.42));
    let mut state = [0; 4 + 4 * PARAMETER_COUNT];
    synth.save_state(&mut state).unwrap();
    assert_eq!(patch_state::decode(&state).unwrap()[STEREO_ECHO], 0.42);
    state[3] = 19;
    assert!(patch_state::decode(&state).is_none());
    assert!(synth.load_state(&state[..4 + 4 * STEREO_ECHO]));
    assert_eq!(synth.parameters[STEREO_WIDTH], 0.85);
    assert_eq!(synth.parameters[STEREO_ECHO], 0.);
}

#[test]
fn repeat_follows_sample_rate_and_disappears_in_mono() {
    for rate in [8000., 44100., 48000., 96000.] {
        let mut stage = StereoWidth::new(rate);
        let delay = (rate * 0.50605).round() as usize;
        let mut first = 0.;
        for i in 0..=2 * delay {
            let mid = if i == 0 { 0.2 } else { 0. };
            let [left, right] = stage.process(mid, 0.85, 0.36);
            assert!((0.5 * (left + right) - mid).abs() < 1e-6);
            if i == delay {
                first = left;
                assert!(first > 0.05);
            } else if i == 2 * delay {
                assert!((left / first - 0.30).abs() < 0.002);
            } else if i.abs_diff(delay) < 10 {
                assert_eq!(left, 0.);
            }
        }
    }
}

#[test]
fn disabling_echo_or_resetting_discards_pending_repeats() {
    for reset in [true, false] {
        let mut echo = StereoEcho::new(48000.);
        echo.blend(0.5, 0., 1., 1., 1.);
        if reset {
            echo.reset();
        } else {
            for _ in 0..64 {
                echo.blend(0., 0., 1., 0., 0.25);
            }
        }
        for _ in 0..26000 {
            assert_eq!(echo.blend(0., 0., 1., 1., 1.), 0.);
        }
    }
}
