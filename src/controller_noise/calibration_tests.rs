use super::*;

#[test]
fn two_point_source_fit_recovers_both_densities_and_rejects_incompatible_spectra() {
    let nominal = NoiseCalibration::default();
    let profile = nominal
        .with_source_spectrum((1000., 5000.), (16000., 2500.))
        .unwrap();
    let parts = Components::default();
    // Independent sinusoidal response check, with a synthetic pair of readings.
    for (hz, target) in [(1000., 5000.), (16000., 2500.)] {
        let mut pole = 0.;
        let mut power = 0.;
        for tick in 0..38400 {
            let input = (std::f64::consts::TAU * hz * tick as f64 / TICK_HZ).sin();
            pole += profile.source_step * (input - pole);
            if tick >= 19200 {
                power += pole * pole;
            }
        }
        let gain = (2. * power / 19200.).sqrt();
        let density = gain * profile.source_ratio * parts.source_rms * 1e9 / (TICK_HZ / 2.).sqrt();
        assert!((density - target).abs() < 1e-7);
    }
    let flat = nominal
        .with_source_spectrum((10., 1000.), (20000., 1000.))
        .unwrap();
    assert_eq!(flat.source_step, 1.);
    for high in [
        (0., 1.),
        (1000., 1.),
        (96000., 1.),
        (2000., 0.),
        (2000., -1.),
        (2000., 5001.),
        (2000., 100.),
        (2000., f64::NAN),
        (f64::INFINITY, 1.),
    ] {
        assert!(nominal.with_source_spectrum((1000., 5000.), high).is_none());
    }
}

#[test]
fn reject_invalid_detector_and_chip_profiles() {
    let profile = NoiseCalibration::default();
    for invalid in [f64::NAN, f64::INFINITY, -20000., 20000.] {
        assert!(profile.with_ba662_offsets(invalid, 0.).is_none());
        assert!(profile.with_ba662_offsets(0., invalid).is_none());
        assert!(profile.with_late_preamp_gain(invalid).is_none());
        assert!(profile.with_gain_control(invalid, 10.).is_none());
        assert!(profile.with_gain_control(4., invalid).is_none());
    }
}

fn measure(profile: NoiseCalibration, early: bool, low: bool, frames: usize) -> f64 {
    let mut board = ControllerNoise {
        calibration: profile,
        ..Default::default()
    };
    let rates = NoiseCoefficients::new(48000.);
    super::tests::rms(&mut board, &rates, early, low, frames)
}

#[test]
fn revised_gain_changes_low_frequency_response_even_with_matched_normal_levels() {
    let mut levels = Vec::new();
    for ratio in [0.5, 1., 2.] {
        let profile = NoiseCalibration::default()
            .with_late_preamp_gain(435. * ratio)
            .unwrap()
            .with_source_ratio(1. / ratio)
            .unwrap()
            .with_gain_control(0., 10.)
            .unwrap();
        let normal = measure(profile, false, false, 48000);
        let low = measure(profile, false, true, 48000);
        println!("IC3 gain {} NORMAL {normal:.5} LOW {low:.5}", 435. * ratio);
        assert!((0.82..0.85).contains(&normal));
        levels.push(low);
    }
    assert!(levels[0] > levels[1] && levels[1] > levels[2]);
}

#[test]
fn detector_capacitance_controls_attack_and_leaves_early_board_unchanged() {
    let profile = NoiseCalibration::default().with_source_ratio(2.).unwrap();
    let small = profile.with_gain_control(4., 5.).unwrap();
    let large = profile.with_gain_control(4., 20.).unwrap();
    assert_eq!(
        measure(small, true, false, 4800),
        measure(large, true, false, 4800)
    );
    assert!(measure(small, false, false, 4800) < measure(large, false, false, 4800));
}

#[test]
fn spectral_calibration_reaches_both_boards_before_the_range_switch() {
    let profile = NoiseCalibration::default();
    let tilted = profile
        .with_source_spectrum((100., 4950.), (16000., 1200.))
        .unwrap();
    for early in [true, false] {
        let normal = measure(tilted, early, false, 4800) / measure(profile, early, false, 4800);
        let low = measure(tilted, early, true, 4800) / measure(profile, early, true, 4800);
        assert!(normal < 0.6 && (0.9..1.1).contains(&low));
    }
}

#[test]
fn service_trim_matches_a_replacement_controller_without_scaling_the_audio_bus() {
    let nominal = NoiseCalibration::default();
    let late = measure(nominal, false, false, 24000);
    for ratio in [0.75, 1.35] {
        let early = nominal.with_source_ratio(ratio).unwrap();
        let before = measure(early, true, false, 24000);
        let matched = early.match_early_level(before, late).unwrap();
        let after = measure(matched, true, false, 24000);
        println!("VR1 match early {before:.5} to late {late:.5}, result {after:.5}");
        assert!((after - late).abs() < 0.003);
        assert_eq!(
            measure(matched, false, false, 100),
            measure(early, false, false, 100)
        );
    }
    for invalid in [f64::NAN, f64::INFINITY, 0., -1., 100.] {
        assert!(nominal.match_early_level(invalid, 1.).is_none());
        assert!(nominal.match_early_level(1., invalid).is_none());
    }
}
