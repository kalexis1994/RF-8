//! Continuous-time reference using RK4, unwarped physical time and exact
//! tanh. This deliberately does not use the production solver coefficients.
use super::*;
use crate::parameters::*;
use std::f64::consts::TAU;

// C45A, C46A, C44A, C47A, C48A, C50A, C49A and the two output couplers.
type Voltages = [f64; 9];

fn derivatives(state: Voltages, source: f64, cutoff: f64) -> Voltages {
    let [low, compensation, feedback, a, b, c, d, shallow, steep] = state;
    let pair = |volts: f64, divider: f64| {
        let scale = 0.05138515824 * divider;
        scale * (volts / scale).tanh()
    };
    let high = source - low;
    let feed_load = 1. / (1. / 10000. + 1. / 101500.);
    let v_plus = (high - compensation) * feed_load / (150000. + feed_load);
    let v_minus = d - feedback;
    let first_drive = high * 68. / 150. + 3.65 * pair(v_plus - v_minus, 101500. / 1500.);
    let ordinary = 2. + 68000. / 560.;
    let first = 1. + 68000. / 560. + 68. / 150.;
    let rate = TAU * cutoff;
    [
        TAU * 390. * pair(high, 150470. / 470.),
        (high - compensation) / (1e-7 * (150000. + feed_load)),
        (d - feedback) / (0.47e-6 * 101500.),
        rate * ordinary / first * pair(first_drive - a, first),
        rate * pair(a - b, ordinary),
        rate * pair(b - c, ordinary),
        rate * pair(c - d, ordinary),
        (b - shallow) / (100470. * 1e-6),
        (d - steep) / (100470. * 1e-6),
    ]
}

fn integrate(state: &mut Voltages, source: f64, hz: f64, step: f64) {
    let advance = |slope: Voltages, fraction: f64| {
        std::array::from_fn(|i| state[i] + fraction * step * slope[i])
    };
    let k1 = derivatives(*state, source, hz);
    let k2 = derivatives(advance(k1, 0.5), source, hz);
    let k3 = derivatives(advance(k2, 0.5), source, hz);
    let k4 = derivatives(advance(k3, 1.), source, hz);
    for i in 0..9 {
        state[i] += step * (k1[i] + 2. * k2[i] + 2. * k3[i] + k4[i]) / 6.;
    }
}

fn compare(rate: f32, subdivisions: usize) -> (f64, f64) {
    let coefficients = FilterCoefficients::new(rate);
    let circuit = coefficients.circuit;
    let mut frame = Panel::default().advance(&PANEL_DEFAULTS, &coefficients, 0.);
    frame.highpass_hz = 390.;
    frame.resonance = 3.65 / MAXIMUM_RESONANCE;
    let mut reference = [0.; 9];
    let mut filter = VoiceFilter::default();
    let mut worst = 0_f64;
    let mut last_error = 0.;
    for index in 0..200 {
        let source = if index % 37 < 17 { 5. } else { -5. };
        let cutoff = if index < 120 { 1250. } else { 2500. };
        frame.tap_index = usize::from(index >= 80);
        let output = filter.process([source / 5.; 4], circuit, frame, cutoff);
        for sample in output {
            for part in 0..subdivisions {
                if part == subdivisions / 2 {
                    let tap = if frame.tap_index == 1 {
                        reference[6] - reference[8]
                    } else {
                        reference[4] - reference[7]
                    };
                    last_error = sample * 5. * 68. / 150. - tap;
                    worst = worst.max(last_error.abs());
                }
                integrate(
                    &mut reference,
                    source,
                    cutoff,
                    circuit.seconds / subdivisions as f64,
                );
            }
        }
    }
    (worst, last_error)
}

#[test]
fn full_level_edges_match_continuous_nonlinear_reference() {
    for rate in [44100., 48000., 96000., 192000.] {
        let (peak, last) = compare(rate, 16);
        let (finer, end) = compare(rate, 32);
        println!(
            "Rate {rate}, peak error {peak:.8} V, reference delta {:.9} V",
            (peak - finer).abs()
        );
        assert!((peak - finer).abs() < 1e-7 && (last - end).abs() < 1e-7);
        assert!(peak < 0.01);
    }
}
