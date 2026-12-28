use super::*;

#[test]
fn controller_step_retains_phase_and_slews_frequency_and_depth() {
    let mut parameters = FACTORY_PROGRAMS[0].1;
    parameters[LFO_SHAPE] = 2.;
    parameters[LFO_RATE_HZ] = 1.;
    parameters[VIBRATO_DEPTH] = 0.;
    parameters[PULSE_WIDTH_MODULATION] = 0.;
    let mut controller = Controller::default();
    let before = Rates::new(&parameters, 48000.);
    for _ in 0..480 {
        controller.advance(&parameters, &before, 0., 0.);
    }
    let start = controller.core.triangle_volts;
    parameters[LFO_RATE_HZ] = 4.;
    parameters[VIBRATO_DEPTH] = 12.;
    parameters[PULSE_WIDTH_MODULATION] = 1.;
    let after = Rates::new(&parameters, 48000.);
    let mut frame = controller.advance(&parameters, &after, 0., 0.);
    assert!(controller.core.triangle_volts > start);
    for _ in 1..480 {
        frame = controller.advance(&parameters, &after, 0., 0.);
    }
    let settled = 1. - (-1_f32).exp();
    assert!((frame.vibrato_octaves - settled).abs() < 1e-6);
    assert!((frame.pulse_width - settled).abs() < 1e-6);
    let log_rate = controller.log_bias_amps.unwrap() - before.log_bias_amps;
    assert!((log_rate - 4f64.ln() * (1. - (-0.010_f64 / 0.00705).exp())).abs() < 1e-11);
}

#[test]
fn switching_taps_does_not_stop_or_reset_the_oscillator() {
    let mut parameters = FACTORY_PROGRAMS[0].1;
    parameters[LFO_RATE_HZ] = 40.;
    let rates = Rates::new(&parameters, 44100.);
    let mut reference = Controller::default();
    let mut switched = Controller::default();
    for index in 0..4096 {
        parameters[LFO_SHAPE] = 0.;
        reference.advance(&parameters, &rates, 1., 0.);
        parameters[LFO_SHAPE] = ((index / 97) % 4) as f32;
        switched.advance(&parameters, &rates, 1., 0.);
        assert_eq!(reference.core.triangle_volts, switched.core.triangle_volts);
        assert_eq!(reference.core.hold_volts, switched.core.hold_volts);
    }
}

#[test]
fn delay_table_matches_numerical_discharge_and_the_emitter_load_line() {
    // Fit constant IC17 bias by numerical quadrature for a four-second
    // descent. Then integrate forward without using the analytic table fit.
    let drive = |tp8: f64| ((tp8 / 151. + 15. / 116.) / THERMAL_PAIR_VOLTS).tanh();
    let subdivisions = 10000;
    let dv = 10.6 / subdivisions as f64;
    let volts_per_second = (0..subdivisions)
        .map(|i| dv / drive(10. - (i as f64 + 0.5) * dv))
        .sum::<f64>()
        / 4.;
    let full_current = 5. * (1. / 120e3 + 1. / 390e3 + 2. / 271e3)
        / (5. * 470. / 68470. / THERMAL_PAIR_VOLTS).tanh();
    let mut volts = 10.;
    let mut largest = 0f64;
    let dt = 1. / 2048.;
    for frame in 1..=8 * 2048 {
        let midpoint = volts - 0.5 * volts_per_second * dt * drive(volts);
        volts -= volts_per_second * dt * drive(midpoint);
        if frame == 4 * 2048 {
            assert!((volts + 0.6).abs() < 1e-7);
        }
        let gain = lookup(&DELAY_GAIN, frame as f64 / 16.);
        // Solve the series resistor plus junction drop directly for current.
        let (mut low, mut high) = (0., full_current);
        for _ in 0..40 {
            let current = 0.5 * (low + high);
            let drop = 0.6 + 0.5 * THERMAL_PAIR_VOLTS * (current / 100e-6).ln();
            if drop + 47e3 * current < -volts {
                low = current;
            } else {
                high = current;
            }
        }
        largest = largest.max((gain - low / full_current).abs());
    }
    println!(
        "Worst absolute delay gain error {largest:.8}, IC17 bias {:.4} uA",
        volts_per_second * 68e-3
    );
    assert!(largest < 0.001);
}
