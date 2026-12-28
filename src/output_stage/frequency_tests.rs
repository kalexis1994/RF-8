//! Coherent sine at the IC1 outputs. Compare the loaded analog transfer
//! before the digital FIR and monitor gain with a continuous-time reference.
use super::*;
use std::f64::consts::TAU;

fn peak_volts(hz: usize, rate: usize) -> [f64; 4] {
    let mut p = FACTORY_PROGRAMS[0].1;
    p[OUTPUT_LEVEL] = 1.;
    let circuit = Circuit::new(&p, rate as f32);
    let mut board = Board::default();
    let samples = rate * SUBSTEPS;
    let window = samples / 20;
    let mut bins = [[0.; 2]; 4];
    for n in 0..samples / 4 + window {
        let (sine, cosine) = (TAU * (n * hz) as f64 / samples as f64).sin_cos();
        let connectors = board.connector_volts([-sine, 0.], &circuit);
        if n >= samples / 4 {
            for (bin, sample) in bins.iter_mut().zip(connectors) {
                bin[0] += sample * sine;
                bin[1] += sample * cosine;
            }
        }
    }
    bins.map(|[s, c]| 2. * s.hypot(c) / window as f64)
}

#[test]
fn physical_connector_levels_follow_feedback_and_coupling_networks() {
    for hz in [20, 1000, 20000] {
        let omega = TAU * hz as f64;
        let low_pass = |seconds: f64| 1. / (1. + (omega * seconds).powi(2)).sqrt();
        let line = 0.5097451274362819 * low_pass(68e3 * 22e-12);
        let output = line / (1. + 1. / 9.2 + 1. / 10.);
        let coupling = 1. / (1. + (1. / (omega * 1260. * 23.5e-6)).powi(2)).sqrt();
        let phones = 0.5097451274362819 * 47. / 68. * low_pass(47e3 * 22e-12) * 8. / 243.;
        let reference = [output, output / 2., line * 600. / 1260. * coupling, phones];
        for rate in [48000, 192000] {
            let actual = peak_volts(hz, rate);
            let errors: [f64; 4] =
                std::array::from_fn(|i| 20. * (actual[i] / reference[i]).log10());
            println!("Connector peaks {hz} Hz, host {rate}: {actual:.7?} V, error dB {errors:.6?}");
            let limit = if hz < 20000 {
                0.001
            } else if rate == 48000 {
                0.25
            } else {
                0.03
            };
            assert!(errors.iter().all(|db| db.abs() < limit));
        }
    }
}
