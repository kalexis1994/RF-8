//! A pole request, half-power point and resonance peak are different
//! measurements. Report all three before comparing to an external sweep.
use super::*;
use crate::parameters::*;
use std::f64::consts::TAU;

const RATE_HZ: f64 = 192000.;
const INTERNAL_HZ: f64 = RATE_HZ * crate::oscillator::SUBSTEPS as f64;

// Measure the transfer before decimation, at the input of the modeled VCA.
// Sub-millivolt excitation keeps the OTA pairs in their small-signal range.
fn impulse_response(early: bool, four_pole: bool, resonance: f32) -> (f64, Vec<f64>) {
    let coefficients = FilterCoefficients::new(RATE_HZ as f32);
    let mut parameters = FACTORY_PROGRAMS[0].1;
    parameters[VCF_CALIBRATION] = f32::from(early);
    parameters[FILTER_CUTOFF] = 1.;
    parameters[HIGHPASS_CUTOFF] = 0.;
    parameters[FILTER_SLOPE] = f32::from(four_pole);
    parameters[RESONANCE] = resonance;
    let frame = Panel::default().advance(&parameters, &coefficients, 0.);
    let pole = frame.cutoff_hz(60, 0.);
    let mut filter = VoiceFilter::default();
    let mut impulse = [0.; crate::oscillator::SUBSTEPS];
    impulse[0] = 1e-4;
    let mut response = Vec::new();
    for _ in 0..16384 {
        response.extend(filter.process(impulse, coefficients.circuit, frame, pole));
        impulse[0] = 0.;
    }
    (pole, response)
}

fn power_at(response: &[f64], hz: f64) -> f64 {
    // Goertzel evaluation at a continuous frequency.
    let coefficient = 2. * (TAU * hz / INTERNAL_HZ).cos();
    let (mut prior, mut previous) = (0., 0.);
    for &sample in response {
        let next = sample + coefficient * previous - prior;
        prior = previous;
        previous = next;
    }
    previous * previous + prior * prior - coefficient * previous * prior
}

fn half_power_hz(response: &[f64], pole: f64) -> f64 {
    let target = power_at(response, 250.) * 0.5;
    let (mut low, mut high) = (0.2 * pole, pole);
    for _ in 0..22 {
        let mid = 0.5 * (high + low);
        if power_at(response, mid) > target {
            low = mid;
        } else {
            high = mid;
        }
    }
    0.5 * (high + low)
}

fn peak_hz(response: &[f64], pole: f64) -> f64 {
    let (mut low, mut high) = (0.7 * pole, 1.2 * pole);
    for _ in 0..28 {
        let third = (high - low) / 3.;
        if power_at(response, low + third) > power_at(response, high - third) {
            high -= third;
        } else {
            low += third;
        }
    }
    0.5 * (high + low)
}

#[test]
fn unmodulated_endpoints_distinguish_corner_from_resonant_peak() {
    for early in [true, false] {
        for four_pole in [false, true] {
            let (pole, flat) = impulse_response(early, four_pole, 0.);
            let (_, resonant) = impulse_response(early, four_pole, 1.);
            let corner = half_power_hz(&flat, pole);
            let peak = peak_hz(&resonant, pole);
            let count = if four_pole { 4 } else { 2 };
            println!(
                "Early {early}, {count} poles, requested {pole:.2} Hz, half power {corner:.2} Hz, peak {peak:.2} Hz"
            );
            // The equal-pole limit neglects first-stage loading and warping.
            let ideal_ratio = (2_f64.powf(1. / f64::from(count)) - 1.).sqrt();
            assert!((corner / pole - ideal_ratio).abs() < 0.01);
            assert!((peak / pole - 1.).abs() < 0.05);
            assert!(power_at(&resonant, peak) > power_at(&resonant, peak * 0.95));
            assert!(power_at(&resonant, peak) > power_at(&resonant, peak * 1.05));
        }
    }
}
