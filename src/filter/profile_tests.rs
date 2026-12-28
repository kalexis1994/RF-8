use super::*;
use crate::parameters::*;

fn controls(early: bool) -> Parameters {
    let mut parameters = FACTORY_PROGRAMS[0].1;
    parameters[VCF_CALIBRATION] = f32::from(early);
    parameters[RESONANCE] = 1.;
    parameters[HIGHPASS_CUTOFF] = 0.;
    parameters[FILTER_CUTOFF] = 1.;
    parameters
}

#[test]
fn width_trim_scales_panel_span_independently_of_keyboard_and_envelope() {
    let profile = FilterCalibration::default().with_width_scale(0.9).unwrap();
    let coefficients = FilterCoefficients::new(48000.);
    for (early, anchor, ratio) in [(true, 0.5, 200_f64), (false, 0.4, 500.)] {
        let read = |cutoff| {
            let mut parameters = controls(early);
            parameters[FILTER_CUTOFF] = cutoff;
            parameters[FILTER_ENVELOPE_DEPTH] = 1.;
            parameters[KEYBOARD_TRACKING] = 1.;
            Panel::default()
                .advance(&parameters, &coefficients, 0.)
                .with_calibration(&profile)
        };
        let base = read(anchor).cutoff_hz(60, 0.);
        assert!((base - 442.).abs() < 0.001);
        assert!(
            (read(1.).cutoff_hz(60, 0.) / read(0.).cutoff_hz(60, 0.) - ratio.powf(0.9)).abs()
                < 1e-9
        );
        assert!((read(anchor).cutoff_hz(72, 1.) / base - 128.).abs() < 1e-10);
    }
    assert!(profile.with_width_scale(f64::NAN).is_none());
    assert!(profile.with_width_scale(0.).is_none());
}

#[test]
fn changing_calibration_slews_log_cutoff_and_loop_gain_together() {
    let coefficients = FilterCoefficients::new(48000.);
    let mut panel = Panel::default();
    let late = panel.advance(&controls(false), &coefficients, 0.);
    let parameters = controls(true);
    let early = Panel::default().advance(&parameters, &coefficients, 0.);
    let mut current = late;
    for _ in 0..480 {
        let next = panel.advance(&parameters, &coefficients, 0.);
        assert!(next.cutoff_hz(60, 0.) < current.cutoff_hz(60, 0.));
        current = next;
    }
    let remaining = (-1_f64).exp();
    let log_hz = |frame: FilterFrame| frame.cutoff_hz(60, 0.).log2();
    assert!(
        (log_hz(current) - log_hz(early) - (log_hz(late) - log_hz(early)) * remaining).abs()
            < 1e-10
    );
    assert!((current.resonance_limit - 3.50 - 0.33 * remaining).abs() < 1e-10);
}

#[test]
fn measured_component_offsets_are_referred_to_the_correct_inputs() {
    let base = FilterCalibration::default();
    for invalid in [f64::INFINITY, f64::NAN, -2001.] {
        assert!(base.with_ba662_offsets_uv(invalid, 0.).is_none());
        assert!(base.with_ba662_offsets_uv(0., invalid).is_none());
    }
    // Separate BA662A measurements from Open Music Labs, applied as
    // sensitivity checks. These parts have no known JP-8 voice assignment.
    let coefficients = FilterCoefficients::new(48000.);
    let mut frame = Panel::default().advance(&controls(false), &coefficients, 0.);
    frame.highpass_hz = 1000.;
    let mut filter = VoiceFilter {
        calibration: base.with_ba662_offsets_uv(250., 0.).unwrap(),
        ..VoiceFilter::default()
    };
    for _ in 0..480 {
        filter.process([0.; 4], coefficients.circuit, frame, 1000.);
    }
    let expected = 250e-6 * (150000. + 470.) / 470.;
    assert!((filter.highpass_memory - expected).abs() < 1e-10);
    frame.highpass_hz = 0.;
    let mut filter = VoiceFilter {
        calibration: base.with_ba662_offsets_uv(0., 30.).unwrap(),
        ..VoiceFilter::default()
    };
    frame.resonance = 0.;
    assert_eq!(
        filter.process([0.; 4], coefficients.circuit, frame, 1000.),
        [0.; 4]
    );
    frame.resonance = 1.;
    for _ in 0..48000 {
        filter.process([0.; 4], coefficients.circuit, frame, 1000.);
    }
    let differential = 30e-6;
    let pair_volts = 2. * 8.617_333_262e-5 * 298.15;
    let expected =
        MAXIMUM_RESONANCE * pair_volts * (differential / pair_volts).tanh() * 101500. / 1500.;
    println!(
        "IC26A +250 µV, referred {:.4} mV. IC25A +30 µV, settled fourth tap {:.4} mV",
        250e-3 * 150470. / 470.,
        filter.output_memory[1] * 1000.
    );
    assert!((filter.output_memory[1] - expected).abs() < 0.00025);
}
