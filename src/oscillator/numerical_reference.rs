use super::integrator::{Integrator, PhaseIntegral, Sweep, Tap};
use super::pitch::charging_current;

fn prepared_sweep(start: f64, cycles: f64) -> (Integrator, Sweep) {
    let mut core = Integrator::default();
    core.advance(charging_current(1.), start);
    let sweep = core.advance(charging_current(cycles), 1.);
    (core, sweep)
}

#[test]
fn sync_matches_independent_midpoint_quadrature() {
    const POINTS: usize = 65536;
    let mut worst_volts = 0_f64;
    for (start, cycles, free_run) in [
        (0.12, 0.4, 0.96),
        (0.73, 0.54, 1.7),
        (0.13, 3.11, 5.03),
        (0., 1., 0.17),
    ] {
        let (_, master) = prepared_sweep(start, cycles);
        for tap in [Tap::Ramp, Tap::Triangle, Tap::Pulse(0.0079)] {
            let (mut core, slave) = prepared_sweep(0.38, free_run);
            let mean = core.synchronized_mean(slave, master, tap);
            let slave_phase = |time: f64| {
                let master_phase = start + time * cycles;
                if master_phase < 1. {
                    (0.38 + time * free_run).fract()
                } else {
                    ((time - (master_phase.floor() - start) / cycles) * free_run).fract()
                }
            };
            let mut sum = 0.;
            for point in 0..POINTS {
                let phase = slave_phase((point as f64 + 0.5) / POINTS as f64);
                sum += match tap {
                    Tap::Ramp => 10. * phase,
                    Tap::Triangle => 20. * (phase - 0.5).abs(),
                    Tap::Pulse(duty) => {
                        if phase < duty {
                            10.
                        } else {
                            0.
                        }
                    }
                    _ => unreachable!(),
                };
            }
            let error = (mean - sum / POINTS as f64).abs();
            assert!(error < 0.005);
            worst_volts = worst_volts.max(error);
            assert!((core.advance(charging_current(1.), 1.).start - slave_phase(1.)).abs() < 1e-12);
        }
    }
    println!("Worst sync mean error {:.6} mV", worst_volts * 1e3);
}

#[test]
fn interpolated_sine_input_obeys_current_balance_off_grid() {
    let mut worst_amperes = 0_f64;
    for point in 0..4096 {
        let phase = (f64::from(point) + 0.37) / 4096.;
        let primitive = |offset| Tap::SineJunction.integral(phase + offset);
        let voltage = (primitive(1e-7) - primitive(-1e-7)) / 2e-7;
        let ramp = 10. * phase;
        let source =
            ramp.max((1e-3 - ramp / 10e3 + voltage / 120e3) / (1. / 15e3 + 1. / 39e3 + 1. / 120e3));
        let diode_current =
            0.2e-3 * (5_f64.powf((voltage - 0.535) / 0.08) - 5_f64.powf((-voltage - 0.535) / 0.08));
        let residual =
            (source - voltage) / 120e3 - (15. + voltage) / 240e3 - voltage / 47e3 - diode_current;
        assert!(residual.abs() < 5e-9);
        worst_amperes = worst_amperes.max(residual.abs());
    }
    println!("Maximum IC13A input residual {:.6} nA", worst_amperes * 1e9);
}

#[test]
fn decimator_preserves_audio_and_rejects_out_of_band_energy() {
    use super::decimator::Decimator;
    let amplitude = |frequency: f64| {
        let mut filter = Decimator::default();
        let mut energy = 0.;
        for index in 0..(64 + 4 * 480) {
            let angle = std::f64::consts::TAU * frequency * f64::from(index) / 192000.;
            filter.push(angle.sin() as f32);
            if index >= 64 && index % 4 == 3 {
                energy += f64::from(filter.output()).powi(2);
            }
        }
        (2. * energy / 480.).sqrt()
    };
    let gain = amplitude(10000.);
    let leakage = amplitude(36000.);
    println!(
        "10 kHz gain {gain:.7}, 36 kHz leakage {:.2} dB",
        20. * leakage.log10()
    );
    assert!((gain - 1.).abs() < 0.001);
    assert!(leakage < 0.001);
}
