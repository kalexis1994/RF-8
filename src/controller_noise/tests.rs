use super::*;
use crate::{Rf8Processor, parameters::*};
use rackforge_plugin_sdk::Processor;

pub(super) fn rms(
    board: &mut ControllerNoise,
    rates: &NoiseCoefficients,
    early: bool,
    low: bool,
    frames: usize,
) -> f64 {
    let mut energy = 0.;
    for _ in 0..frames {
        for volts in board.sample(rates, early, low, 0).audio_volts {
            energy += f64::from(volts).powi(2);
        }
    }
    (energy / (frames * SUBSTEPS) as f64).sqrt()
}

#[test]
fn service_level_bandwidth_and_controller_independence() {
    let rates = NoiseCoefficients::new(48000.);
    for early in [false, true] {
        let mut white = ControllerNoise::default();
        let mut low = ControllerNoise::default();
        let mut other = ControllerNoise::default();
        let mut energy = [0.; 2];
        let mut previous = [0.; 2];
        let mut differences = [0.; 2];
        let mut product = 0.;
        let mut peak = [0_f64; 2];
        for _ in 0..96000 {
            let a = white.sample(&rates, early, false, 0);
            let b = low.sample(&rates, early, true, 0);
            let c = other.sample(&rates, early, false, 1);
            assert_eq!(a.sample_hold.volts == b.sample_hold.volts, early);
            for step in 0..SUBSTEPS {
                product += f64::from(a.audio_volts[step] * c.audio_volts[step]);
                for (i, sample) in [a.audio_volts[step], b.audio_volts[step]]
                    .into_iter()
                    .enumerate()
                {
                    let volts = f64::from(sample);
                    energy[i] += volts * volts;
                    differences[i] += (volts - previous[i]).powi(2);
                    peak[i] = peak[i].max(volts.abs());
                    previous[i] = volts;
                }
            }
        }
        let rms = energy.map(|sum| (sum / (2. * TICK_HZ)).sqrt());
        let tilt = differences[1] / differences[0];
        let correlation = product / energy[0];
        println!(
            "early={early} TP4 RMS {rms:.5?} V, peaks {peak:.4?} V, difference ratio {tilt:.6}, cross product {correlation:.6}"
        );
        assert!((0.79..0.86).contains(&rms[0]));
        let expected_low = if early { 0.624 } else { 0.728 };
        assert!((rms[1] - expected_low).abs() < 0.035);
        assert!(tilt < 0.04 && peak[1] < 5.);
        assert!(correlation.abs() < 0.01);
    }
}

#[test]
fn only_the_revised_preamp_regulates_source_level() {
    let rates = NoiseCoefficients::new(48000.);
    for early in [false, true] {
        let mut board = ControllerNoise::default();
        let nominal = rms(&mut board, &rates, early, false, 48000);
        board.calibration = board.calibration.with_source_ratio(2.).unwrap();
        let attack = rms(&mut board, &rates, early, false, 960);
        rms(&mut board, &rates, early, false, 96000);
        let settled = rms(&mut board, &rates, early, false, 48000);
        board.calibration = board.calibration.with_source_ratio(1.).unwrap();
        let recovery = rms(&mut board, &rates, early, false, 960);
        rms(&mut board, &rates, early, false, 96000);
        let restored = rms(&mut board, &rates, early, false, 48000);
        println!(
            "early={early} nominal {nominal:.4}, attack {attack:.4}, settled {settled:.4}, recovery {recovery:.4}, restored {restored:.4}"
        );
        assert!(attack > 1.7 * nominal);
        assert!((restored - nominal).abs() < 0.04);
        if early {
            assert!((settled / nominal - 2.).abs() < 0.04);
            assert!((recovery - nominal).abs() < 0.06);
        } else {
            assert!(settled > nominal && settled < 1.5 * nominal);
            assert!(recovery < 0.8 * nominal);
        }
    }
}

#[test]
fn equal_elapsed_time_produces_identical_board_state_and_integrated_audio() {
    for early in [false, true] {
        let mut reference = None;
        for rate in [8000, 8001, 44100, 48000, 96000, 384000] {
            let rates = NoiseCoefficients::new(rate as f32);
            let mut board = ControllerNoise::default();
            let mut area = 0.;
            for index in 0..rate {
                let frame = board.sample(&rates, early, false, 0);
                area += frame.audio_volts.map(f64::from).iter().sum::<f64>() / rates.substep_hz;
                if index < 100 {
                    let mut elapsed = 0.;
                    frame
                        .sample_hold
                        .track(0., 1. / f64::from(rate), |_, dt| elapsed += dt);
                    assert!((elapsed - 1. / f64::from(rate)).abs() < 1e-15);
                }
            }
            let (expected_area, expected_node) =
                *reference.get_or_insert((area, board.nodes.audio));
            assert_eq!(board.nodes.audio, expected_node);
            assert!((area - expected_area).abs() < 1e-8);
        }
    }
}

#[test]
fn calibration_is_independent_of_patches_and_rejects_invalid_data() {
    let nominal = NoiseCalibration::default();
    for invalid in [f64::NAN, f64::INFINITY, -0.01, 4.1] {
        assert!(nominal.with_source_ratio(invalid).is_none());
        assert!(nominal.with_early_trim_ohms(invalid * 47e3).is_none());
    }
    let profiles = [
        nominal.with_source_ratio(0.7).unwrap(),
        nominal.with_early_trim_ohms(14000.).unwrap(),
    ];
    let mut synth = Rf8Processor::default();
    synth.set_noise_calibration(profiles);
    assert!(synth.prepare(44100., 128, 0, 1));
    assert!(synth.load_preset("jp-36"));
    synth.reset();
    assert_eq!(
        synth
            .performance
            .noise_sources
            .each_ref()
            .map(|s| s.calibration),
        profiles
    );
}

#[test]
fn previous_programs_use_the_revised_board_and_invalid_states_are_atomic() {
    let mut synth = Rf8Processor::default();
    for (_, parameters) in legacy_programs::<58>() {
        let mut previous = b"RF8\x09".to_vec();
        for value in &parameters[..58] {
            previous.extend(value.to_le_bytes());
        }
        assert!(synth.set_parameter(NOISE_BOARD as u32, 1.));
        assert!(synth.load_state(&previous));
        assert_eq!(synth.parameters, parameters);
        assert_eq!(synth.parameters[NOISE_BOARD], 0.);
        assert!(synth.set_parameter(NOISE_BOARD as u32, 1.));
        let mut state = [0; 4 + 4 * PARAMETER_COUNT];
        assert_eq!(synth.save_state(&mut state), Some(state.len()));
        assert_eq!(&state[..4], b"RF8\x14");
        assert_eq!(&state[4..236], &previous[4..]);
        assert!(synth.set_parameter(NOISE_BOARD as u32, 0.));
        assert!(synth.load_state(&state));
        let recalled = synth.parameters;
        assert_eq!(recalled[NOISE_BOARD], 1.);
        for invalid in [f32::NAN, -1., 0.5, 2.] {
            state[236..240].copy_from_slice(&invalid.to_le_bytes());
            assert!(!synth.load_state(&state));
            assert_eq!(synth.parameters, recalled);
        }
    }
}

#[test]
fn early_series_trim_affects_the_tl082_path_only() {
    let rates = NoiseCoefficients::new(48000.);
    for early in [false, true] {
        let [high, nominal, low] = [0., 23.5e3, 47e3].map(|ohms| {
            let mut board = ControllerNoise::default();
            board.calibration = board.calibration.with_early_trim_ohms(ohms).unwrap();
            rms(&mut board, &rates, early, false, 4800)
        });
        if early {
            assert!(high > 3. * nominal && low < 0.6 * nominal);
        } else {
            assert_eq!(high, nominal);
            assert_eq!(low, nominal);
        }
    }
}

#[test]
fn mixer_load_at_controller_tp4_preserves_the_tr7_tap() {
    let open = NoiseCoefficients::new(48000.);
    let connected = NoiseCoefficients::new(48000.).with_mixer_load(true);
    for early in [false, true] {
        for low in [false, true] {
            let mut source = ControllerNoise::default();
            let mut loaded = ControllerNoise::default();
            let mut direct_power = 0.;
            let mut loaded_power = 0.;
            for _ in 0..48000 {
                let a = source.sample(&open, early, low, 0);
                let b = loaded.sample(&connected, early, low, 0);
                assert_eq!(a.sample_hold.volts, b.sample_hold.volts);
                direct_power += a
                    .audio_volts
                    .map(|v| f64::from(v).powi(2))
                    .iter()
                    .sum::<f64>();
                loaded_power += b
                    .audio_volts
                    .map(|v| f64::from(v).powi(2))
                    .iter()
                    .sum::<f64>();
            }
            let ratio = (loaded_power / direct_power).sqrt();
            println!("Controller TP4 early={early} low={low} loaded/open RMS {ratio:.5}");
            assert!((0.84..0.94).contains(&ratio));
        }
    }
}
