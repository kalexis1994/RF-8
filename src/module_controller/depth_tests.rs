use super::*;
use crate::{PWM_SPAN, oscillator::scanned_pwm_movement};

#[test]
fn bias_currents_are_monotonic_and_invertible_at_every_code() {
    let nominal = ScanCalibration::module();
    let fitted = nominal.with_vibrato_anchor(29, 0.13453).unwrap();
    for profile in [nominal, fitted] {
        let mut previous = (-1., -1.);
        for code in 0..=255u8 {
            let volts = f64::from(code) * 5. / 256.;
            let pitch = profile.depth(VIBRATO_DEPTH, volts, 0.);
            let pwm = ScanCalibration::pwm_gain(code);
            assert!(pitch > previous.0 && pwm > previous.1);
            assert_eq!(profile.vibrato_code(pitch.into()), Some(code));
            assert_eq!(ScanCalibration::pwm_code(pwm), Some(code));
            previous = (pitch, pwm);
        }
        assert_eq!(previous, (12., 1.));
        assert_eq!(profile.vibrato_code(0.), Some(0));
        assert_eq!(profile.vibrato_code(12.), Some(255));
    }
    assert!((fitted.depth(VIBRATO_DEPTH, 29. * 5. / 256., 0.) - 0.13453).abs() < 1e-6);
    assert_eq!(nominal.vibrato_code(0.13453), Some(29));
    for input in [f64::NAN, f64::INFINITY, -1., 13.] {
        assert!(nominal.with_vibrato_anchor(29, input).is_none());
        assert!(nominal.vibrato_code(input).is_none());
        assert!(ScanCalibration::pwm_code(input).is_none());
    }
    for code in [0, 255] {
        assert!(nominal.with_vibrato_anchor(code, 1.).is_none());
    }
}

#[test]
fn one_sided_pwm_starts_at_square_and_narrows_at_every_depth() {
    let mut last_span = -1.;
    for code in 0..=255u8 {
        let depth = ScanCalibration::pwm_gain(code) as f32;
        let duty = |input| 0.5 + 0.5 * f64::from(scanned_pwm_movement(input, depth));
        let narrow = duty(1.);
        let wide = duty(-1.);
        assert!(narrow >= 0.5 - PWM_SPAN - 1e-7 && wide <= 0.5 && wide >= narrow);
        assert!((0.5 * (wide + narrow) - duty(0.)).abs() < 1e-7);
        assert!(wide - narrow >= last_span);
        last_span = wide - narrow;
        assert!((duty(-2.) - 0.5).abs() < 1e-8);
        assert!((duty(2.) - (0.5 - PWM_SPAN * f64::from(depth))).abs() < 1e-7);
    }
    assert!((last_span - 0.89 * PWM_SPAN).abs() < 1e-7);
}

#[test]
fn c22_retains_voltage_across_source_changes_and_precedes_the_junction() {
    let mut raw = PANEL_DEFAULTS;
    raw[CONTROL_PATH] = 1.;
    raw[PWM_SOURCE] = 0.;
    raw[PULSE_WIDTH_MODULATION] = 1.;
    let timing = Default::default();
    let hz = 48000.;
    let mut board = Board::new(&raw, hz, &timing, ScanCalibration::module());
    board.advance(&raw, hz, &timing);
    raw[PWM_SOURCE] = 1.;
    raw[PULSE_WIDTH] = 0.5;
    board.edit(&raw, hz, &timing);
    board.advance(&raw, hz, &timing);
    assert!((f64::from(board.settings[PULSE_WIDTH]) - (0.5 - PWM_SPAN)).abs() < 1e-7);
    for _ in 0..480 {
        board.advance(&raw, hz, &timing);
    }
    let volts = board.post_voltages[2];
    assert!((1.7..2.3).contains(&volts));
    let gain = (0.5 - f64::from(board.settings[PULSE_WIDTH])) / PWM_SPAN;
    assert!(gain < volts / 5. - 0.05);
    for _ in 0..4800 {
        board.advance(&raw, hz, &timing);
    }
    assert_eq!(board.settings[PULSE_WIDTH], 0.5);
    raw[PWM_SOURCE] = 2.;
    board.edit(&raw, hz, &timing);
    board.advance(&raw, hz, &timing);
    assert!(board.settings[PULSE_WIDTH_MODULATION] < 0.001);
    for _ in 0..8000 {
        board.advance(&raw, hz, &timing);
    }
    assert!((board.settings[PULSE_WIDTH_MODULATION] - 1.).abs() < 1e-5);
}
