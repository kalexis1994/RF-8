use super::*;

#[test]
fn converter_loading_changes_both_controller_settling_times() {
    let rates = Rates::new(&FACTORY_PROGRAMS[0].1, 48000.);
    let micros = |step: f64| -1e6 * rates.seconds / (-step).ln_1p();
    assert!((micros(rates.frequency_step) - 248.218).abs() < 0.001);
    assert!((micros(rates.delay_step) - 250.181).abs() < 0.001);
    let mut parameters = FACTORY_PROGRAMS[0].1;
    parameters[LFO_RATE_HZ] = 1.;
    let mut controller = Controller::default();
    controller.advance(&parameters, &Rates::new(&parameters, 48000.), 0., 0.);
    let start = controller.log_bias_amps.unwrap();
    parameters[LFO_RATE_HZ] = 40.;
    parameters[LFO_DELAY_SECONDS] = 4.;
    let rates = Rates::new(&parameters, 48000.);
    for _ in 0..12 {
        controller.advance(&parameters, &rates, 0., 0.);
    }
    let fraction = (controller.log_bias_amps.unwrap() - start) / 40f64.ln();
    assert!((fraction - (1. - (-250_f64 / 248.218).exp())).abs() < 1e-6);
    assert!(
        (controller.delay_seconds.unwrap() / 4. - (1. - (-250_f64 / 250.181).exp())).abs() < 1e-6
    );
}

#[test]
fn falling_edge_opens_the_gate_until_base_current_recovers() {
    assert!((oscillator::gate_aperture_seconds() - 447.0134e-6).abs() < 1e-10);
    let mut parameters = FACTORY_PROGRAMS[0].1;
    parameters[LFO_RATE_HZ] = 10.;
    for rate in [8000, 44100, 48000, 96000, 384000] {
        let mut controller = Controller::default();
        let rates = Rates::new(&parameters, rate as f32);
        for sample in 1..=rate / 20 {
            let time = f64::from(sample) / f64::from(rate);
            controller.advance(&parameters, &rates, 2., 0.);
            let acquisition = (time - 0.025).clamp(0., 447.013417e-6);
            let reference = 2. * (1. - (-acquisition / 10.2e-6).exp());
            assert!((controller.core.hold_volts - reference).abs() < 1e-8);
        }
    }
}

#[test]
fn leakage_and_aperture_apply_only_in_their_respective_intervals() {
    let mut parameters = FACTORY_PROGRAMS[0].1;
    parameters[LFO_RATE_HZ] = 1.;
    let rates = Rates::new(&parameters, 48000.);
    let calibration = LfoCalibration::default()
        .with_sample_hold(68., 1000., 68.)
        .unwrap();
    let mut controller = Controller {
        calibration,
        ..Default::default()
    };
    for _ in 0..24000 {
        controller.advance(&parameters, &rates, 1., 0.);
    }
    // Before opening C4 accumulates 0.25 mV. It tracks for one time
    // constant, then gains another 1 mV/s until the half-period.
    let expected = 1. - (1. - 0.00025) / std::f64::consts::E + (0.25 - 68e-6) * 0.001;
    assert!((controller.core.hold_volts - expected).abs() < 1e-8);
    for invalid in [f64::NAN, f64::INFINITY, -10000., 1e6] {
        assert!(calibration.with_sample_hold(invalid, 150., 0.).is_none());
        assert!(calibration.with_sample_hold(400., invalid, 0.).is_none());
        assert!(calibration.with_sample_hold(400., 150., invalid).is_none());
    }
}

#[test]
fn tr7_tracks_board_ticks_across_fractional_frame_edges() {
    use crate::controller_noise::{ControllerNoise, NoiseCoefficients};
    let mut parameters = FACTORY_PROGRAMS[0].1;
    parameters[LFO_RATE_HZ] = 11.;
    for early in [false, true] {
        let mut reference = None;
        for rate in [8000, 44100, 48000, 96000, 384000] {
            let rates = Rates::new(&parameters, rate as f32);
            let source_rates = NoiseCoefficients::new(rate as f32);
            let mut source = ControllerNoise::default();
            let mut controller = Controller::default();
            for _ in 0..rate / 10 {
                let frame = source.sample(&source_rates, early, true, 0);
                controller.advance_with_noise(&parameters, &rates, &frame.sample_hold, 0.);
            }
            let held = controller.core.hold_volts;
            assert!(held.abs() > 0.001);
            let expected = *reference.get_or_insert(held);
            assert!(
                (held - expected).abs() < 1e-7,
                "{rate} Hz, {held} vs {expected}"
            );
        }
    }
}
