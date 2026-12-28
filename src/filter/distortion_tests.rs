use super::*;
use std::f64::consts::TAU;

#[test]
fn biased_pairs_match_exact_centered_current_and_slope() {
    let nominal = FilterCalibration::default();
    for invalid in [0., 2.1, f64::NAN] {
        assert!(
            nominal
                .with_ir3109_transfer([invalid; 4], [0.; 4])
                .is_none()
        );
    }
    for invalid in [-0.11, 0.11, f64::INFINITY, f64::NAN] {
        assert!(
            nominal
                .with_ir3109_transfer([1.; 4], [invalid; 4])
                .is_none()
        );
    }
    let profile = nominal
        .with_ir3109_transfer([0.5, 0.95, 1.2, 2.], [-0.1, 0., 0.01, 0.1])
        .unwrap();
    for pair in profile.pairs {
        let offset = pair.imbalance.atanh();
        let gain = 1. - pair.imbalance.powi(2);
        for index in -800..=800 {
            let drive = index as f64 / 100.;
            let volts = drive * pair.scale;
            let actual = pair.linearize(volts);
            let exact = (drive + offset).tanh();
            let value = (exact - pair.imbalance) / gain;
            assert!(((actual.slope * volts + actual.intercept) / pair.scale - value).abs() < 2e-6);
            assert!((actual.slope - (1. - exact * exact) / gain).abs() < 4e-6);
        }
    }
}

// Coherent 1 kHz sine directly into R145. Disconnect both BA662s,
// the output couplers and VCA so H2..H9 belong to the IR3109 cascade.
fn harmonics(profile: FilterCalibration, peak_to_peak: f64, period: usize) -> [[f64; 9]; 2] {
    let circuit = Circuit::new(0.001 / period as f64);
    let steps = profile.steps(circuit, 1000.);
    let mut core = cascade::Cascade::default();
    let mut bins = [[(0., 0.); 9]; 2];
    for index in 0..period * 16 {
        let phase = TAU * (index % period) as f64 / period as f64;
        let taps = core.advance(
            0.5 * peak_to_peak * phase.sin(),
            0.,
            steps,
            0.,
            circuit.feedback,
            &profile.pairs,
        );
        if index < period * 15 {
            continue;
        }
        for (tap, spectrum) in taps.into_iter().zip(&mut bins) {
            for (harmonic, (real, imaginary)) in spectrum.iter_mut().enumerate() {
                let (sine, cosine) = (phase * (harmonic + 1) as f64).sin_cos();
                *real += tap * cosine;
                *imaginary -= tap * sine;
            }
        }
    }
    bins.map(|spectrum| {
        spectrum.map(|(real, imaginary)| real.hypot(imaginary) * 2. / period as f64)
    })
}

fn distortion(spectrum: [f64; 9]) -> f64 {
    spectrum[1..].iter().map(|h| h * h).sum::<f64>().sqrt() / spectrum[0]
}

#[test]
fn harmonic_distortion_tracks_drive_imbalance_and_internal_rate() {
    let nominal = FilterCalibration::default();
    let mut previous = [0.; 2];
    for swing in [1., 5., 10.] {
        let reference = harmonics(nominal, swing, 768);
        let spectra = harmonics(nominal, swing, 192);
        for (tap, spectrum) in spectra.into_iter().enumerate() {
            let thd = distortion(spectrum);
            println!(
                "{swing} Vpp, {} poles, H1 {:.6} V peak, THD {:.6}%",
                2 * tap + 2,
                spectrum[0],
                thd * 100.
            );
            assert!(spectrum[1] < spectrum[0] * 1e-10);
            assert!(thd > previous[tap] && thd < 0.05);
            assert!((thd / distortion(reference[tap]) - 1.).abs() < 0.005);
            previous[tap] = thd;
        }
    }
    let offset = nominal
        .with_ir3109_transfer([1.; 4], [0.01, 0., 0., 0.])
        .unwrap();
    let driven = nominal.with_ir3109_transfer([0.8; 4], [0.; 4]).unwrap();
    for (tap, spectrum) in harmonics(offset, 10., 192).into_iter().enumerate() {
        let ratio = spectrum[1] / spectrum[0];
        println!(
            "1% first pair imbalance, {} poles, H2 {:.3} dBc",
            2 * tap + 2,
            20. * ratio.log10()
        );
        assert!((0.0001..0.01).contains(&ratio));
        assert!(distortion(harmonics(driven, 10., 192)[tap]) > previous[tap]);
    }
}
