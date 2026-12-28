//! Compare individual devices with independent static and transient references.
use super::*;
use crate::parameters::*;
use std::f64::consts::TAU;

#[test]
fn tr25_obeys_the_emitter_equation_across_the_entire_trim_range() {
    let mut worst = 0_f64;
    for trim in [0., NOMINAL_LEVEL_TRIM_OHMS, 23500., 47000.] {
        let profile = AmplifierCalibration::from_trims(trim, 0.5, 0.).unwrap();
        for index in 1..=4000 {
            let envelope = index as f32 / 4000.;
            let current = profile.envelope.amps(envelope);
            let input = 10. * f64::from(envelope);
            let mut low = 0.;
            let mut high = 200e-6;
            for _ in 0..48 {
                let trial: f64 = (low + high) * 0.5;
                let drop = 0.6 + 0.02569257912 * (trial / 100e-6).ln();
                if trial * (56000. + trim) + drop < input {
                    low = trial;
                } else {
                    high = trial;
                }
            }
            worst = worst.max((current - high).abs());
        }
    }
    println!("TR25 worst error {:.4} nA", worst * 1e9);
    assert!(worst < 2e-9);
}

#[test]
fn transimpedance_and_summing_stages_match_continuous_step_response() {
    let mut worst = 0_f64;
    for rate in [8000., 44100., 48000., 96000., 192000., 384000.] {
        let dt = 0.25 / rate;
        let rates = OutputRates::new(dt);
        let mut output = output::Output::default();
        for sample in 1..=48 {
            let value = output.advance(15e-6, rates);
            let t = sample as f64 * dt;
            let voice = 1.5e-6;
            let mixer = 1.034e-6;
            let a = (-t / voice).exp();
            let b = (-t / mixer).exp();
            let reference = -1.5 * 47. / 70.2 * (1. - (voice * a - mixer * b) / (voice - mixer));
            worst = worst.max((value - reference).abs());
            assert!((output.tp6_volts - 1.5 * 68. / 70.2 * (1. - a)).abs() < 1e-12);
        }
    }
    println!("Two-pole maximum step error {worst:e}");
    assert!(worst < 1e-12);
}

// Coherent 1 kHz drive directly into the selected VCA input. Exclude
// oscillator, filters, final decimator, master gain and safety limiter.
fn spectrum(peak: f64, rate: usize, offset_uv: f64) -> [f64; 9] {
    let mut amplifier = Amplifier {
        calibration: AmplifierCalibration::from_trims(NOMINAL_LEVEL_TRIM_OHMS, 0.5, offset_uv)
            .unwrap(),
        ..Amplifier::default()
    };
    let dt = 1. / rate as f64;
    let level = Controller::default().advance(&FACTORY_PROGRAMS[0].1, ControllerRates::new(dt), 0.);
    let rates = OutputRates::new(dt / SUBSTEPS as f64);
    let period = rate / 1000;
    let angle = TAU / (period * SUBSTEPS) as f64;
    let mut bins = [[0.; 2]; 9];
    for sample in 0..4 * period {
        let phase = |substep| angle * ((sample % period) * SUBSTEPS + substep) as f64;
        let input = std::array::from_fn(|i| phase(i).sin() * peak);
        // Preserve the original normalized gain reference for this spectrum.
        let output = amplifier
            .process(input, 1., level, rates)
            .map(|v| -v * 68. / (1.5 * 47.));
        if sample < 3 * period {
            continue;
        }
        for (index, value) in output.into_iter().enumerate() {
            for (harmonic, bin) in bins.iter_mut().enumerate() {
                let (sin, cos) = (phase(index) * (harmonic + 1) as f64).sin_cos();
                bin[0] += sin * value;
                bin[1] += cos * value;
            }
        }
    }
    bins.map(|[sin, cos]| sin.hypot(cos) * 2. / (period * SUBSTEPS) as f64)
}

#[test]
fn ic28_compresses_and_generates_odd_harmonics_with_balanced_inputs() {
    let mut last_gain = f64::INFINITY;
    let mut previous_distortion = 0.;
    for peak in [0.1, 0.5, 1., 2.] {
        let response = spectrum(peak, 48000, 0.);
        let reference = spectrum(peak, 192000, 0.);
        let gain = response[0] / peak;
        let distortion = response[1..]
            .iter()
            .map(|value| value * value)
            .sum::<f64>()
            .sqrt()
            / response[0];
        println!(
            "Drive {:.4} Vpp, gain {gain:.6}, THD {:.6}%",
            2. * peak * OUTPUT_VOLTS_PER_UNIT,
            100. * distortion
        );
        assert!(response[1] < 1e-10);
        assert!(gain < last_gain && distortion > previous_distortion);
        assert!((response[2] / response[0] / (reference[2] / reference[0]) - 1.).abs() < 0.002);
        last_gain = gain;
        previous_distortion = distortion;
    }
    let offset = spectrum(1., 48000, 250.);
    println!(
        "Unbalanced H2 {:.3} dBc",
        20. * (offset[1] / offset[0]).log10()
    );
    assert!(offset[1] / offset[0] > 0.0001);
}

#[test]
fn c97_limits_edges_and_level_automation_settles_at_zero() {
    for rate in [8000, 48000, 96000, 384000] {
        let mut controls = FACTORY_PROGRAMS[0].1;
        controls[VCA_LFO_MODULATION] = 3.;
        let mut controller = Controller::default();
        let rates = ControllerRates::new(1. / rate as f64);
        let idle = controller.advance(&controls, rates, 0.);
        let first = controller.advance(&controls, rates, -1.);
        let mut plateau = first;
        for _ in 0..rate / 100 {
            plateau = controller.advance(&controls, rates, -1.);
        }
        assert!(idle.0 > first.0 && first.0 > plateau.0);
        controls[VCA_LEVEL] = 0.;
        let mut last = plateau.0;
        for _ in 0..rate / 8 {
            let next = controller.advance(&controls, rates, -1.).0;
            assert!(next <= last);
            last = next;
        }
        assert_eq!(last, 0.);
    }
}
