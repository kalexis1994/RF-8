//! Independent continuous-time complex transfer. All frequencies here
//! precede decimation and the common VCA output gain.
use super::*;
use crate::parameters::*;
use std::f64::consts::TAU;

#[path = "linear_response.rs"]
mod linear_response;
use linear_response::{Phasor, analog_response};

fn measured_response(hz: f64, highpass: f64, feedback: f64, steep: bool) -> Phasor {
    let coefficients = FilterCoefficients::new(48000.);
    let mut frame = Panel::default().advance(&PANEL_DEFAULTS, &coefficients, 0.);
    frame.tap_index = usize::from(steep);
    frame.highpass_hz = highpass;
    frame.resonance = feedback / MAXIMUM_RESONANCE;
    let mut filter = VoiceFilter::default();
    let mut measured = Phasor(0., 0.);
    let phase = |n: usize| TAU * hz * n as f64 / 192000.;
    const AMPLITUDE: f64 = 1e-5;
    for group in 0..9600 {
        let samples = std::array::from_fn(|i| AMPLITUDE * phase(group * 4 + i).cos());
        let output = filter.process(samples, coefficients.circuit, frame, 1000.);
        if group >= 4800 {
            for (i, volts) in output.into_iter().enumerate() {
                let (sine, cosine) = phase(group * 4 + i).sin_cos();
                measured.0 += volts * cosine;
                measured.1 -= volts * sine;
            }
        }
    }
    measured.multiply(Phasor(2. / (19200. * AMPLITUDE), 0.))
}

#[test]
fn both_taps_match_the_continuous_response_in_gain_and_phase() {
    let mut worst_db = 0_f64;
    let mut worst_degrees = 0_f64;
    for steep in [false, true] {
        for (hz, highpass, feedback) in [
            (100., 100., 0.),
            (200., 0., 2.),
            (1000., 0., 0.),
            (1000., 120., 3.7),
            (4000., 0., 0.),
            (4000., 600., 3.2),
        ] {
            let reference = analog_response(hz, 1000., highpass, feedback, steep);
            let observed = measured_response(hz, highpass, feedback, steep);
            let error = observed.multiply(reference.inverse());
            worst_db = worst_db.max(error.db().abs());
            worst_degrees = worst_degrees.max(error.1.atan2(error.0).to_degrees().abs());
            println!(
                "{} poles, {hz} Hz, HP {highpass}, feedback {feedback}, {:.4} dB",
                if steep { 4 } else { 2 },
                observed.db()
            );
        }
    }
    println!("Worst error {worst_db:.5} dB, {worst_degrees:.5} deg");
    assert!(worst_db < 0.25 && worst_degrees < 2.);
}

#[test]
fn intermediate_resonance_matches_the_closed_loop_on_both_taps() {
    for early in [false, true] {
        let mut previous = -100.;
        for slider in [0., 0.25, 0.5, 0.75, 1.] {
            let mut parameters = PANEL_DEFAULTS;
            parameters[RESONANCE] = slider;
            parameters[VCF_CALIBRATION] = f32::from(early);
            let frame = Panel::default().advance(&parameters, &FilterCoefficients::new(48000.), 0.);
            let feedback = frame.resonance * frame.resonance_limit;
            for steep in [false, true] {
                let measured = measured_response(1000., 0., feedback, steep).db();
                let reference = analog_response(1000., 1000., 0., feedback, steep).db();
                println!("Early {early}, slider {slider}, steep {steep}, 1 kHz {measured:.4} dB");
                assert!((measured - reference).abs() < 0.04);
                if steep {
                    assert!(measured > previous);
                    previous = measured;
                }
            }
        }
    }
}

#[test]
fn slope_switch_preserves_the_fourth_stage_and_feedback_memory() {
    let coefficients = FilterCoefficients::new(48000.);
    let mut frame = Panel::default().advance(&PANEL_DEFAULTS, &coefficients, 0.);
    frame.resonance = 1.;
    let mut switched = VoiceFilter::default();
    let mut continuous = VoiceFilter::default();
    for sample in 0..512 {
        let input = if sample < 10 { [1.; 4] } else { [0.; 4] };
        frame.tap_index = if sample < 16 {
            0
        } else if sample < 32 {
            2
        } else {
            1
        };
        let actual = switched.process(input, coefficients.circuit, frame, 1200.);
        frame.tap_index = 1;
        let reference = continuous.process(input, coefficients.circuit, frame, 1200.);
        if sample >= 32 {
            assert_eq!(actual, reference);
        }
        if sample == 7 {
            assert_ne!(actual, reference);
        }
    }
}

#[test]
fn charged_filter_rejects_a_steady_mixer_bias_on_every_tap() {
    for rate in [8000., 44100., 48000., 96000.] {
        let coefficients = FilterCoefficients::new(rate);
        for corner in [0., 75.] {
            let mut filter = VoiceFilter::default();
            filter.calibration = filter
                .calibration
                .with_ba662_offsets_uv(120., -180.)
                .unwrap();
            let mut frame = Panel::default().advance(&PANEL_DEFAULTS, &coefficients, 0.);
            frame.highpass_hz = corner;
            frame.resonance = 0.6;
            filter.initialize_bias(4., frame);
            for step in 0..60 {
                frame.tap_index = step % 3;
                let output = filter.process(
                    [0.8; crate::oscillator::SUBSTEPS],
                    coefficients.circuit,
                    frame,
                    11000.,
                );
                assert!(output.iter().all(|v| v.abs() < 1e-10));
            }
            // A subsequent input change must still pass through the charged network.
            let changed = filter.process(
                [1.; crate::oscillator::SUBSTEPS],
                coefficients.circuit,
                frame,
                11000.,
            );
            assert!(changed.iter().any(|v| v.abs() > 1e-6));
        }
    }
}
