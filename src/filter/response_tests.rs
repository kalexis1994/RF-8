//! Independent continuous-time complex transfer. All frequencies here
//! precede decimation and the common VCA output gain.
use super::*;
use crate::parameters::*;
use std::f64::consts::TAU;

#[derive(Clone, Copy)]
struct Phasor(f64, f64);

impl Phasor {
    fn multiply(self, rhs: Self) -> Self {
        Self(
            self.0 * rhs.0 - self.1 * rhs.1,
            self.0 * rhs.1 + self.1 * rhs.0,
        )
    }
    fn inverse(self) -> Self {
        let squared = self.0 * self.0 + self.1 * self.1;
        Self(self.0 / squared, -self.1 / squared)
    }
    fn add_scaled_to_unity(self, factor: f64) -> Self {
        Self(1. + factor * self.0, factor * self.1)
    }
    fn db(self) -> f64 {
        20. * self.0.hypot(self.1).log10()
    }
}

fn analog_response(hz: f64, highpass: f64, feedback: f64, steep: bool) -> Phasor {
    let low = |pole| Phasor(1., hz / pole).inverse();
    let high = |pole: f64| Phasor(1., -pole / hz).inverse();
    let first = 1000. * (2. + 68000. / 560.) / (1. + 68000. / 560. + 68000. / 150000.);
    let second = low(first).multiply(low(1000.));
    let fourth = second.multiply(low(1000.)).multiply(low(1000.));
    let load = 1. / (1. / 10000. + 1. / 101500.);
    let compensation = high(1. / (TAU * 1e-7 * (150000. + load)))
        .add_scaled_to_unity(feedback * load / (150000. + load) * 150. / 68.);
    let denominator = fourth
        .multiply(high(1. / (TAU * 0.47e-6 * 101500.)))
        .add_scaled_to_unity(feedback);
    let tap = if steep { fourth } else { second };
    high(highpass)
        .multiply(compensation)
        .multiply(tap)
        .multiply(denominator.inverse())
        .multiply(high(1. / (TAU * 1e-6 * 100470.)))
}

fn measured_response(hz: f64, highpass: f64, feedback: f64, steep: bool) -> Phasor {
    let coefficients = FilterCoefficients::new(48000.);
    let mut frame = Panel::default().advance(&FACTORY_PROGRAMS[0].1, &coefficients, 0.);
    frame.four_pole = steep;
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
            let reference = analog_response(hz, highpass, feedback, steep);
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
            let mut parameters = FACTORY_PROGRAMS[0].1;
            parameters[RESONANCE] = slider;
            parameters[VCF_CALIBRATION] = f32::from(early);
            let frame = Panel::default().advance(&parameters, &FilterCoefficients::new(48000.), 0.);
            let feedback = frame.resonance * frame.resonance_limit;
            for steep in [false, true] {
                let measured = measured_response(1000., 0., feedback, steep).db();
                let reference = analog_response(1000., 0., feedback, steep).db();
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
    let mut frame = Panel::default().advance(&FACTORY_PROGRAMS[0].1, &coefficients, 0.);
    frame.resonance = 1.;
    let mut switched = VoiceFilter::default();
    let mut continuous = VoiceFilter::default();
    for sample in 0..512 {
        let input = if sample < 10 { [1.; 4] } else { [0.; 4] };
        frame.four_pole = sample >= 32;
        let actual = switched.process(input, coefficients.circuit, frame, 1200.);
        frame.four_pole = true;
        let reference = continuous.process(input, coefficients.circuit, frame, 1200.);
        if sample >= 32 {
            assert_eq!(actual, reference);
        }
        if sample == 7 {
            assert_ne!(actual, reference);
        }
    }
}
