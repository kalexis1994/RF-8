use super::*;
use crate::parameters::*;
use std::f64::consts::TAU;

#[test]
fn bias_curves_are_monotone_and_preserve_bypass_and_trims() {
    let mut previous = [0.; 2];
    for index in 0..=2048 {
        let position = index as f64 / 2048.;
        let corner = controls::highpass_corner(position);
        let feedback = controls::feedback_fraction(position);
        assert!(corner >= previous[0] && feedback >= previous[1]);
        previous = [corner, feedback];
        if index % 256 == 0 {
            println!(
                "{position:.3} HP {corner:.2} Hz, feedback {feedback:.5}, late {:.4}, early {:.4}",
                feedback * MAXIMUM_RESONANCE,
                feedback * 3.5
            );
        }
    }
    assert_eq!(controls::highpass_corner(0.), 0.);
    assert_eq!(controls::feedback_fraction(0.), 0.);
    assert_eq!(previous[1], 1.);
    assert!((1100.0..1200.).contains(&previous[0]));
    assert!((0.42..0.46).contains(&controls::feedback_fraction(0.5)));
}

#[test]
fn measured_highpass_corners_follow_the_loaded_controller() {
    let circuit = Circuit::new(1. / 192000.);
    for position in [0.125, 0.25, 0.5, 0.75, 1.] {
        let hz = controls::highpass_corner(position);
        let mut memory = 0.;
        let step = circuit.prewarp(hz);
        let period = 192000. / hz;
        let mut input_power = 0.;
        let mut output_power = 0.;
        for n in 0..(24. * period).round() as usize {
            let input = 0.001 * (TAU * n as f64 / period).sin();
            let output = transconductance::highpass(&mut memory, input, step, 0.);
            if n as f64 >= 8. * period {
                input_power += input * input;
                output_power += output * output;
            }
        }
        let db = 10. * (output_power / input_power).log10();
        println!("{hz:.2} Hz, {db:.4} dB");
        assert!((db + 10. * 2_f64.log10()).abs() < 0.01);
    }
}

#[test]
fn loaded_hpf_settles_faster_than_buffered_resonance_and_returns_to_bypass() {
    let mut parameters = FACTORY_PROGRAMS[0].1;
    parameters[HIGHPASS_CUTOFF] = 0.;
    let mut panel = Panel::default();
    let coefficients = FilterCoefficients::new(48000.);
    let mut frame = panel.advance(&parameters, &coefficients, 0.);
    parameters[HIGHPASS_CUTOFF] = 1.;
    for _ in 0..480 {
        frame = panel.advance(&parameters, &coefficients, 0.);
    }
    let expected = controls::highpass_corner(1. - (-62_f64 / 22.).exp());
    assert!((frame.highpass_hz - expected).abs() < 1e-7);
    parameters[HIGHPASS_CUTOFF] = 0.;
    for _ in 0..6000 {
        frame = panel.advance(&parameters, &coefficients, 0.);
    }
    assert_eq!(frame.highpass_hz, 0.);
}

#[test]
fn measured_controls_replace_nominal_bias_without_double_counting_c45() {
    let highpass = [0., 10., 20., 50., 100., 300., 610., 800., 1400.];
    let feedback = [0., 0.01, 0.06, 0.2, 0.4, 0.52, 0.67, 0.75, 1.];
    let base = FilterCalibration::default();
    for invalid in [-1., 121., f64::NAN, f64::INFINITY] {
        let mut bad = highpass;
        bad[3] = invalid;
        assert!(base.with_control_curves(bad, feedback).is_none());
    }
    assert!(base.with_control_curves(highpass, [0.; 9]).is_none());
    let profile = base.with_control_curves(highpass, feedback).unwrap();
    let mut parameters = FACTORY_PROGRAMS[0].1;
    parameters[HIGHPASS_CUTOFF] = 0.5625;
    parameters[RESONANCE] = 0.8125;
    let coefficients = FilterCoefficients::new(48000.);
    let panel = Panel::default().advance(&parameters, &coefficients, 0.);
    let frame = panel.for_voice(0, &profile);
    assert_eq!(frame.highpass_hz, 200.);
    assert!((frame.resonance - 0.71).abs() < 1e-12);
    let mut first = VoiceFilter {
        calibration: profile,
        ..VoiceFilter::default()
    };
    let mut second = VoiceFilter {
        calibration: profile.with_capacitances_pf(340., [240.; 4]).unwrap(),
        ..VoiceFilter::default()
    };
    assert_eq!(
        first.process([1.; 4], coefficients.circuit, frame, 1000.),
        second.process([1.; 4], coefficients.circuit, frame, 1000.)
    );
}

#[test]
fn eight_physical_profiles_are_repeatable_and_centered() {
    let mut parameters = FACTORY_PROGRAMS[0].1;
    parameters[FILTER_CUTOFF] = 0.4;
    parameters[HIGHPASS_CUTOFF] = 0.5;
    parameters[RESONANCE] = 1.;
    let coefficients = FilterCoefficients::new(48000.);
    let render = |frame: FilterFrame| {
        let mut voice = VoiceFilter::default();
        let mut samples = [0.; 192];
        for (index, sample) in samples.iter_mut().enumerate() {
            let input = if index == 0 { 1. } else { 0. };
            *sample = voice.process(
                [input; 4],
                coefficients.circuit,
                frame,
                frame.cutoff_hz(60, 0.),
            )[3];
        }
        samples
    };
    for spread in [0., 1.] {
        parameters[VCF_SPREAD] = spread;
        let panel = Panel::default().advance(&parameters, &coefficients, 0.);
        let mut previous = Vec::new();
        let mut sum = [0.; 3];
        for index in 0..8 {
            let frame = panel.for_voice(index, &FilterCalibration::default());
            let cents = 1200. * (frame.cutoff_hz(60, 0.) / panel.cutoff_hz(60, 0.)).log2();
            let feedback = frame.resonance * frame.resonance_limit;
            let hp = frame.highpass_hz;
            if spread > 0. {
                println!("Voice {index}, {cents:.3} cents, HP {hp:.2}, feedback {feedback:.4}");
            }
            sum[0] += cents;
            sum[1] += feedback - MAXIMUM_RESONANCE;
            sum[2] += hp - panel.highpass_hz;
            assert!(feedback < 4.);
            let output = render(frame);
            assert_eq!(output, render(frame));
            for prior in &previous {
                assert_eq!(&output == prior, spread == 0.);
            }
            previous.push(output);
        }
        assert!(sum.into_iter().all(|value| value.abs() < 1e-8));
    }
}

#[test]
fn scanned_hpf_follows_r158_and_c35_into_four_voice_inputs() {
    let mut settings = FACTORY_PROGRAMS[0].1;
    settings[CONTROL_PATH] = 1.;
    settings[HIGHPASS_CUTOFF] = 0.;
    let rates = FilterCoefficients::new(48000.);
    let mut panel = Panel::default();
    assert_eq!(panel.advance(&settings, &rates, 0.).highpass_hz, 0.);
    settings[HIGHPASS_CUTOFF] = 1.;
    let mut steady = Panel::default();
    let full = steady.advance(&settings, &rates, 0.).highpass_hz;
    let mut actual = 0.;
    for _ in 0..480 {
        actual = panel.advance(&settings, &rates, 0.).highpass_hz;
    }
    settings[HIGHPASS_CUTOFF] = (1. - (-26f64 / 22.).exp()) as f32;
    let expected = Panel::default().advance(&settings, &rates, 0.).highpass_hz;
    assert!((actual - expected).abs() < 0.001);
    println!("Scanned HPF after 10 ms {actual:.3} Hz, endpoint {full:.3} Hz");
    assert!((2500.0..2900.).contains(&full));
}
