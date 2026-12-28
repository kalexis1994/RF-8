use super::*;

fn settings(rise: f32, spread: f32, seconds: f64) -> ThermalCoefficients {
    let mut parameters = FACTORY_PROGRAMS[0].1;
    parameters[THERMAL_RISE_CELSIUS] = rise;
    parameters[TUNING_SPREAD_CENTS] = spread;
    ThermalCoefficients::new(&parameters, seconds)
}

#[test]
fn divider_compensates_most_of_the_absolute_temperature_slope() {
    let local_slope = (divider_gain(0.001) - divider_gain(-0.001)) / 0.002 / divider_gain(0.);
    println!(
        "Divider {:.2} ppm/K, target {:.2} ppm/K, pivot {EQUAL_CURRENT_HZ:.3} Hz",
        local_slope * 1e6,
        1e6 / REFERENCE_KELVIN
    );
    assert!((0.0031..0.00335).contains(&local_slope));
    assert_eq!(slope_change(0., 0.), 0.);
    assert!(slope_change(10., 10.).abs() < 0.1 * slope_change(10., 0.).abs());
}

#[test]
fn sixteen_fixed_residuals_are_centered_and_bounded() {
    let mut bank = ThermalBank::default();
    let coefficients = settings(0., 3., 1.);
    let offsets =
        |drifts: [[PitchDrift; 2]; 8]| drifts.map(|pair| pair.map(|drift| drift.apply(0.) * 1200.));
    let first = offsets(bank.advance(&coefficients));
    assert_eq!(first, offsets(bank.advance(&coefficients)));
    let mut values = first.as_flattened().to_vec();
    values.sort_by(f64::total_cmp);
    for (index, cents) in values.into_iter().enumerate() {
        assert!((cents - (index as f64 * 2. - 15.) / 5.).abs() < 1e-12);
    }
}

#[test]
fn shared_die_and_independent_contacts_follow_elapsed_audio_time() {
    let mut reference = ThermalBank::default();
    let expected = reference.advance(&settings(10., 0., 1.));
    for rate in [44100, 48000, 96000, 192000] {
        let coefficients = settings(10., 0., 1. / f64::from(rate));
        let mut bank = ThermalBank::default();
        for _ in 1..rate {
            bank.advance(&coefficients);
        }
        let actual = bank.advance(&coefficients);
        for (a, b) in actual.as_flattened().iter().zip(expected.as_flattened()) {
            assert!((a.apply(4.75) - b.apply(4.75)).abs() < 1e-12);
        }
    }
    assert!(expected[0][0].apply(4.75) < expected[1][0].apply(4.75));
    let package = reference.arrays[0];
    assert!(package.die_rise > package.sensor_rise[0]);
    assert!(package.sensor_rise[0] > package.sensor_rise[1]);
}

#[test]
fn soak_and_cooling_preserve_the_equal_current_pivot() {
    let mut bank = ThermalBank::default();
    for seconds in [30., 270., 1500.] {
        let coefficients = settings(10., 0., seconds);
        let drift = bank.advance(&coefficients)[0][0];
        let cents = |volts| (drift.apply(volts) - volts) * 1200.;
        println!(
            "After +{seconds} s, die +{:.4} K, sensor +{:.4} K, A440 {:+.4} ct, 7040 Hz {:+.4} ct",
            bank.arrays[0].die_rise,
            bank.arrays[0].sensor_rise[0],
            cents(4.75),
            cents(8.75)
        );
        assert!(cents(coefficients.pivot_volts).abs() < 1e-10);
        assert!(cents(4.75) > 0. && cents(8.75) < 0.);
    }
    assert!(bank.arrays.iter().all(|array| array.die_rise > 9.96));
    assert!((bank.arrays[0].die_rise - 10. * (1. - (-6_f64).exp())).abs() < 1e-12);
    let bypass = bank.advance(&settings(0., 0., 300.));
    assert_eq!(bypass[0][0].apply(4.75), 4.75);
    assert!((3.6..3.7).contains(&bank.arrays[0].die_rise));
}
