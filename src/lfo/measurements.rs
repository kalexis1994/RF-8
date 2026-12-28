use super::oscillator::{TRIP_VOLTS, saw_volts};
use super::*;

fn controls(hz: f32, form: f32) -> Parameters {
    let mut parameters = FACTORY_PROGRAMS[0].1;
    parameters[LFO_RATE_HZ] = hz;
    parameters[LFO_SHAPE] = form;
    parameters[VIBRATO_DEPTH] = 12.;
    parameters[PULSE_WIDTH_MODULATION] = 1.;
    parameters
}

#[test]
fn timing_capacitor_and_service_trim_scale_periods_at_fractional_edges() {
    for (rate, hz) in [
        (8000, 0.05),
        (8000, 40.),
        (44100, 37.),
        (48000, 40.),
        (96000, 40.),
        (384000, 40.),
    ] {
        let parameters = controls(hz, 2.);
        let rates = Rates::new(&parameters, rate as f32);
        for (trim, scale) in [
            (LfoCalibration::default(), 1.),
            (LfoCalibration::service_reference(), 0.75),
            (
                LfoCalibration::default()
                    .with_timing_capacitance_nf(58.75)
                    .unwrap(),
                0.8,
            ),
        ] {
            let mut controller = Controller {
                calibration: trim,
                ..Default::default()
            };
            let period = f64::from(rate) / (f64::from(hz) * scale);
            let mut edges = 0;
            for frame in 1..=(period * 3.).ceil() as usize {
                let falling = controller.core.falling;
                controller.advance(&parameters, &rates, 0., 0.);
                assert!(controller.core.triangle_volts.abs() <= TRIP_VOLTS + 1e-10);
                if falling != controller.core.falling {
                    let expected = (0.25 + 0.5 * edges as f64) * period;
                    assert!((frame as f64 - expected).abs() <= 1.0001);
                    edges += 1;
                }
            }
            assert_eq!(edges, 6);
        }
    }
}

#[test]
fn tp5_midpoint_step_changes_sign_across_the_trim_range() {
    let mismatch =
        |profile| saw_volts(-TRIP_VOLTS, false, profile) - saw_volts(-TRIP_VOLTS, true, profile);
    assert!(mismatch(LfoCalibration::default()).abs() < 1e-12);
    assert!(mismatch(LfoCalibration::from_trims(40., 0., 4.).unwrap()) < -1.);
    assert!(mismatch(LfoCalibration::from_trims(40., 100e3, 4.).unwrap()) > 0.5);
}

#[test]
fn diode_network_obeys_current_balance_between_table_knots() {
    let slope = (0.455890 - 0.355913) / (32.9802_f64 / 4.45257).ln();
    let leakage = 4.45257e-6 / (0.355913 / slope).exp_m1();
    for i in 0..10000 {
        let triangle = TRIP_VOLTS * i as f64 / 10000.;
        let volts = lookup(&SINE_VOLTS, triangle * 1024. / 5.) * 0.94 / (1. + 56. / 4.7);
        let imbalance =
            (triangle - volts) / 100e3 - volts / 15e3 - 2. * leakage * (volts / slope).sinh();
        assert!(imbalance.abs() < 1e-9);
    }
}

#[test]
fn section_twenty_two_square_plateaus_reach_two_octaves_peak_to_peak() {
    let parameters = controls(10., 2.);
    let rates = Rates::new(&parameters, 48000.);
    let mut controller = Controller::default();
    for index in 0..4800 {
        let frame = controller.advance(&parameters, &rates, 0., 0.);
        if index == 600 || index == 2400 {
            let expected = if index == 600 { 1. } else { -1. };
            assert_eq!(frame.vibrato_octaves, expected);
            assert_eq!(frame.filter, expected);
            assert_eq!(frame.pulse_width, expected);
            assert_eq!(frame.shared, expected);
        }
    }
    let mut parameters = controls(10., 2.);
    parameters[VIBRATO_DEPTH] = 0.;
    let mut wheel = Controller::default();
    for _ in 0..600 {
        wheel.advance(&parameters, &rates, 0., 1.);
    }
    assert_eq!(
        wheel.advance(&parameters, &rates, 0., 1.).vibrato_octaves,
        1. / 12.
    );
}

#[test]
fn random_tap_samples_controller_noise_even_when_deselected() {
    let mut parameters = controls(10., 0.);
    let rates = Rates::new(&parameters, 48000.);
    let mut controller = Controller::default();
    for _ in 0..4000 {
        controller.advance(&parameters, &rates, 1.25, 0.);
    }
    assert!((controller.core.hold_volts - 1.25).abs() < 1e-8);
    parameters[LFO_SHAPE] = 3.;
    for _ in 0..4000 {
        controller.advance(&parameters, &rates, -1.5, 0.);
    }
    assert!((controller.core.hold_volts - 1.25).abs() < 1e-8);
    assert!(controller.advance(&parameters, &rates, -1.5, 0.).shared > 0.4);
    for _ in 0..800 {
        controller.advance(&parameters, &rates, -1.5, 0.);
    }
    assert!((controller.core.hold_volts + 1.5).abs() < 1e-8);
    assert!(controller.advance(&parameters, &rates, 0., 0.).shared < -0.5);
}

#[test]
fn four_seconds_marks_the_onset_and_the_core_runs_during_delay() {
    let mut parameters = controls(3.1, 2.);
    parameters[LFO_DELAY_SECONDS] = 4.;
    for rate in [8000, 44100, 96000] {
        let rates = Rates::new(&parameters, rate as f32);
        let mut controller = Controller::default();
        controller.trigger_delay();
        for _ in 0..rate * 4 - 1 {
            controller.advance(&parameters, &rates, 1., 0.);
        }
        let frame = controller.advance(&parameters, &rates, 1., 0.);
        assert!(frame.shared.abs() > 0.001 && frame.shared.abs() < 0.03);
        assert!(controller.core.triangle_volts.abs() > 1.);
        for _ in 0..rate * 4 {
            controller.advance(&parameters, &rates, 0., 0.);
        }
        assert_eq!(
            controller.advance(&parameters, &rates, 0., 0.).shared.abs(),
            1.
        );
    }
    assert!(DELAY_GAIN.windows(2).all(|pair| pair[0] <= pair[1]));
    assert_eq!(DELAY_GAIN[1024], 1.);
    println!(
        "Relative LM-26 gain at 0, 4, 5, 6, 7, 8 seconds {:?}",
        [0, 512, 640, 768, 896, 1024].map(|index| DELAY_GAIN[index])
    );
}

#[test]
fn waveform_peaks_and_symmetry_at_the_controller() {
    for form in 0..3 {
        let parameters = controls(5., form as f32);
        let rates = Rates::new(&parameters, 48000.);
        let mut controller = Controller::default();
        let mut low = 15f32;
        let mut high = -15f32;
        let mut sum = 0.;
        for sample in 0..19200 {
            let volts = 5. * controller.advance(&parameters, &rates, 0., 0.).shared;
            if sample >= 9600 {
                low = low.min(volts);
                high = high.max(volts);
                sum += f64::from(volts);
            }
        }
        println!(
            "Wave {form} LM-26 low {low:.6}, high {high:.6}, mean {:.6} V",
            sum / 9600.
        );
        assert!((9.9..11.5).contains(&(high - low)));
        if form != 1 {
            assert!(sum.abs() < 1e-4);
        }
    }
}

#[test]
fn malformed_trims_are_rejected() {
    for bad in [f64::NAN, f64::INFINITY, -1., 1e6] {
        assert!(LfoCalibration::from_trims(bad, 50e3, 4.).is_none());
        assert!(LfoCalibration::from_trims(40., bad, 4.).is_none());
        assert!(LfoCalibration::from_trims(40., 50e3, bad).is_none());
        assert!(
            LfoCalibration::default()
                .with_timing_capacitance_nf(bad)
                .is_none()
        );
    }
}
