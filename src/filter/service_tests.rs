use super::*;
use crate::parameters::*;

fn setup(cutoff: f32, tracking: f32, depth: f32) -> FilterFrame {
    workshop_setup(cutoff, tracking, depth, false)
}

fn workshop_setup(cutoff: f32, tracking: f32, depth: f32, early: bool) -> FilterFrame {
    let mut parameters = FACTORY_PROGRAMS[0].1;
    parameters[VCF_CALIBRATION] = f32::from(early);
    parameters[FILTER_CUTOFF] = cutoff;
    parameters[KEYBOARD_TRACKING] = tracking;
    parameters[FILTER_ENVELOPE_DEPTH] = depth;
    parameters[HIGHPASS_CUTOFF] = 0.;
    parameters[RESONANCE] = 1.;
    parameters[FILTER_SLOPE] = 0.;
    Panel::default().advance(&parameters, &FilterCoefficients::new(48000.), 0.)
}

#[test]
fn late_workshop_adjustments_thirteen_through_sixteen() {
    let tracking = setup(0.4, 1., 0.);
    let c2 = tracking.cutoff_hz(60, 0.);
    assert!((tracking.cutoff_hz(84, 0.) / c2 - 4.).abs() < 1e-10);
    let low = setup(0., 0., 1.);
    let high = setup(1., 0., 1.);
    let bias = ((50. / low.cutoff_hz(60, 0.)).log2() / 6.) as f32;
    assert!((low.cutoff_hz(60, bias) - 50.).abs() < 0.001);
    assert!((high.cutoff_hz(60, bias) - 25000.).abs() < 0.01);
    let envelope = setup(0.4, 0., 1.);
    assert!((envelope.cutoff_hz(60, 1.) / envelope.cutoff_hz(60, 0.) - 64.).abs() < 1e-8);
    assert!((setup(0.4, 0., 0.).cutoff_hz(84, 0.) - 442.).abs() < 0.001);
    println!(
        "Panel only {:.3} .. {:.3} Hz, auxiliary bias {bias:.5}",
        low.cutoff_hz(60, 0.),
        high.cutoff_hz(60, 0.)
    );
}

#[test]
fn service_oscillation_and_normal_decay_are_distinct() {
    let circuit = Circuit::new(1. / 192000.);
    let workshop = FilterCalibration::from_service_trims(24.6, 1.00657, 4.1).unwrap();
    for (key, hz, profile, expected) in [
        (60, 442., workshop, true),
        (84, 1768., workshop, true),
        (60, 442., FilterCalibration::default(), false),
    ] {
        let control = setup(0.4, 1., 0.).with_calibration(&profile);
        let steps = profile.steps(circuit, control.cutoff_hz(key, 0.));
        let gain = profile.feedback_gain.unwrap_or(control.resonance_limit);
        let mut core = cascade::Cascade::default();
        let mut previous = 0.;
        let mut crossings = Vec::new();
        let mut peak = 0_f64;
        for index in 0..384000 {
            let input = if index == 0 { 1. } else { 0. };
            let output = core.advance(input, 0., steps, gain, circuit.feedback, &profile.pairs)[1];
            if index >= 288000 {
                if previous < 0. && output >= 0. {
                    crossings.push(index);
                }
                peak = peak.max(output.abs());
            }
            previous = output;
        }
        println!("Target {hz} Hz, loop {gain}, late peak {peak:.6} V");
        if expected {
            assert!((0.05..3.).contains(&peak));
            let measured = (crossings.len() - 1) as f64 * 192000.
                / (crossings.last().unwrap() - crossings.first().unwrap()) as f64;
            println!("Observed {measured:.3} Hz");
            assert!((measured / hz - 1.).abs() < 0.001);
        } else {
            assert!(peak < 0.001);
        }
    }
}

// Section 17 is a drawing without calibrated axes. Compare the first
// and last complete peak-to-trough excursions in a positive half-cycle.
fn ring_ratio(host_rate: f64, early: bool) -> f64 {
    let frame = workshop_setup(1., 0., 0., early);
    let cutoff = frame.cutoff_hz(60, 0.);
    let mut filter = VoiceFilter::default();
    let test_tone_hz = if early {
        442.
    } else {
        442. * 2_f64.powf(7. / 12.)
    };
    let half_period = (host_rate / (2. * test_tone_hz)).round() as usize;
    let circuit = Circuit::new(0.25 / host_rate);
    let mut output = Vec::new();
    for half in 0..41 {
        let wave = if half % 2 == 0 { 1. } else { -1. };
        for _ in 0..half_period {
            let samples = filter.process([wave; 4], circuit, frame, cutoff);
            if half == 40 {
                output.extend(samples);
            }
        }
    }
    let extrema: Vec<_> = output
        .windows(3)
        .filter(|w| (w[1] - w[0]) * (w[2] - w[1]) < 0.)
        .map(|w| w[1])
        .collect();
    let spans: Vec<_> = extrema
        .windows(2)
        .map(|peaks| (peaks[1] - peaks[0]).abs())
        .collect();
    spans.last().unwrap() / spans[0]
}

#[test]
fn resonance_adjustment_seventeen() {
    for rate in [44100., 48000., 96000., 192000., 384000.] {
        for early in [false, true] {
            let ratio = ring_ratio(rate, early);
            println!("Rate {rate}, early {early}, ring ratio {ratio:.5}");
            assert!((ratio - 0.25).abs() < 0.05);
        }
    }
}

fn pulse_swing(cutoff: f64, early: bool) -> f64 {
    let mut frame = setup(1., 0., 0.);
    frame.resonance = 0.;
    let mut filter = VoiceFilter::default();
    let test_tone_hz = 442. * 2_f64.powf(15. / 12.) * if early { 1. } else { 4. };
    let rate = test_tone_hz * 96.;
    let circuit = Circuit::new(0.25 / rate);
    let mut peak = 0_f64;
    for sample in 0..96 * 32 {
        let input = if sample % 96 < 48 { 1. } else { -1. };
        for value in filter.process([input; 4], circuit, frame, cutoff) {
            if sample >= 96 * 31 {
                peak = peak.max(value.abs());
            }
        }
    }
    peak * 2.
}

#[test]
fn lfo_depth_adjustment_twenty_three() {
    let mut parameters = FACTORY_PROGRAMS[0].1;
    parameters[FILTER_CUTOFF] = 1.;
    parameters[KEYBOARD_TRACKING] = 0.;
    parameters[FILTER_LFO_DEPTH] = 1.;
    for early in [false, true] {
        parameters[VCF_CALIBRATION] = f32::from(early);
        let swing = |lfo| {
            let frame =
                Panel::default().advance(&parameters, &FilterCoefficients::new(48000.), lfo);
            pulse_swing(frame.cutoff_hz(if early { 60 } else { 84 }, 0.), early)
        };
        let ratio = swing(-1.) / swing(1.);
        println!("Early {early}, LFO swing ratio {ratio:.5}");
        assert!((ratio - 0.5).abs() < 0.01);
    }
}

#[test]
fn panel_voltage_follows_elapsed_time_and_does_not_slew_audio_modulation() {
    for rate in [8000, 44100, 48000, 96000, 192000, 384000] {
        let mut panel = Panel::default();
        let mut parameters = FACTORY_PROGRAMS[0].1;
        parameters[RESONANCE] = 0.;
        parameters[FILTER_LFO_DEPTH] = 1.;
        let coefficients = FilterCoefficients::new(rate as f32);
        panel.advance(&parameters, &coefficients, 0.);
        parameters[RESONANCE] = 1.;
        for _ in 1..rate / 100 {
            panel.advance(&parameters, &coefficients, 0.);
        }
        let frame = panel.advance(&parameters, &coefficients, 0.);
        assert!((frame.resonance - controls::feedback_fraction(1. - (-1_f64).exp())).abs() < 1e-11);
        let full = panel.advance(&parameters, &coefficients, 1.);
        assert!((full.cutoff_hz(60, 0.) / frame.cutoff_hz(60, 0.) - 2.49_f64.exp2()).abs() < 1e-10);
    }
}

#[test]
fn switching_rates_and_extreme_drive_remain_bounded() {
    for rate in [8000., 44100., 48000., 96000., 192000., 384000.] {
        let circuit = Circuit::new(0.25 / rate);
        let mut filter = VoiceFilter {
            calibration: FilterCalibration::from_service_trims(100., 1., 4.5)
                .unwrap()
                .with_capacitances_pf(340., [120., 480., 120., 240.])
                .unwrap(),
            ..VoiceFilter::default()
        };
        let mut frame = setup(1., 0., 0.);
        frame.highpass_hz = 3000.;
        for index in 0..8000 {
            frame.four_pole = index % 3 == 0;
            let hz = [0.001, 0.15999 * rate, 0.16001 * rate, 1e7][(index / 7) % 4];
            let input = if index % 17 < 8 { 2. } else { -2. };
            for output in filter.process([input; 4], circuit, frame, hz) {
                assert!(
                    output.is_finite() && output.abs() < 12.,
                    "{rate} Hz, frame {index}, output {output}"
                );
            }
        }
    }
}

#[test]
fn early_width_and_bias_match_workshop_timebases() {
    let low = workshop_setup(0., 0., 1., true);
    let high = workshop_setup(1., 0., 1., true);
    let bias = ((100. / low.cutoff_hz(60, 0.)).log2() / 6.) as f32;
    assert!((low.cutoff_hz(60, bias) - 100.).abs() < 0.001);
    assert!((high.cutoff_hz(60, bias) - 20000.).abs() < 0.01);
    assert_eq!(workshop_setup(0.5, 0., 0., true).cutoff_hz(60, 0.), 442.);
    println!(
        "Early panel only {:.3} .. {:.3} Hz, bias {bias:.5}",
        low.cutoff_hz(60, 0.),
        high.cutoff_hz(60, 0.)
    );
}
