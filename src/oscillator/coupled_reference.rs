//! Independent local reference. Direct voltages, no audio tables, waveform
//! primitives, production pitch smoother or production reset routine.
use super::*;

const MASTER_HZ: f64 = 3500.;
const SLAVE_HZ: f64 = 7200.;
const BASE_HZ: f64 = 1200.;

fn junction_at(phase: f64) -> f64 {
    let mut bounds = [-0.6, 0.6];
    for _ in 0..32 {
        let voltage = (bounds[0] + bounds[1]) * 0.5;
        let active = (1e-3 - phase * 1e-3 + voltage / 120e3) / (1. / 15e3 + 1. / 39e3 + 1. / 120e3);
        let source = active.max(10. * phase);
        let current = (source - voltage) / 120e3 - (voltage + 15.) / 240e3 - voltage / 47e3;
        let diode =
            0.2e-3 * (5_f64.powf((voltage - 0.535) / 0.08) - 5_f64.powf((-voltage - 0.535) / 0.08));
        bounds[usize::from(diode > current)] = voltage;
    }
    (bounds[0] + bounds[1]) * 0.5
}

#[derive(Clone, Copy)]
struct Scene {
    master: f64,
    slave: f64,
    tap: Tap,
    seconds: f64,
}

fn reference(scene: Scene, steps: usize) -> [f64; 2] {
    let dt = scene.seconds / steps as f64;
    let mut master = scene.master;
    let mut slave = scene.slave;
    let mut pitch = (MASTER_HZ / 440.).log2();
    let mut feedback = 0.;
    for _ in 0..steps {
        let phase = (slave + SLAVE_HZ * dt * 0.5).fract();
        let selector = match scene.tap {
            Tap::Ramp => 10. * phase,
            Tap::Pulse(duty) => {
                if phase < duty {
                    10.
                } else {
                    0.
                }
            }
            Tap::SineJunction => {
                let input = junction_at(phase);
                let mid = input + (feedback - input) * (-dt / 20e-6).exp();
                feedback = input + (feedback - input) * (-dt / 10e-6).exp();
                input + 10. * mid
            }
            _ => unreachable!(),
        };
        let target = (BASE_HZ / 440.).log2() + 0.3 * selector;
        let midpoint = target + (pitch - target) * (-dt / 400e-6).exp();
        pitch = target + (pitch - target) * (-dt / 200e-6).exp();
        let hz = 440. * midpoint.exp2();
        master += hz * dt;
        slave = if master >= 1. {
            (master - 1.) * SLAVE_HZ / hz
        } else {
            (slave + SLAVE_HZ * dt).fract()
        };
        master = master.fract();
    }
    [pitch + 4.75, master]
}

fn errors(actual: [f64; 2], expected: [f64; 2]) -> [f64; 2] {
    let phase = (actual[1] - expected[1]).abs();
    [(actual[0] - expected[0]).abs(), phase.min(1. - phase)]
}

fn simulate<const CORRECT: bool>(scene: Scene, path: &PitchPath) -> [f64; 2] {
    let mut pair = OscillatorPair::default();
    pair.master.advance(10e-9, scene.master);
    pair.slave.advance(10e-9, scene.slave);
    pair.pitch[0].advance(4.75 + (MASTER_HZ / 440.).log2(), 1.);
    let controls = Controls {
        first_tap: Tap::Triangle,
        second_tap: scene.tap,
        synchronized: true,
        targets: [
            4.75 + (BASE_HZ / 440.).log2(),
            4.75 + (SLAVE_HZ / 440.).log2(),
        ],
    };
    assert!(
        pair.advance_coupled::<CORRECT>(&controls, path)
            .volts
            .into_iter()
            .all(f64::is_finite)
    );
    [pair.pitch[0].volts, pair.master.advance(0., 0.).start]
}

#[test]
fn feedback_tracks_reset_inside_the_same_interval() {
    let mut settings = FACTORY_PROGRAMS[0].1;
    settings[CROSS_MODULATION] = 0.5;
    for rate in [44100., 48000., 96000.] {
        let path = PitchPath::new(&settings, rate);
        let mut worst = [0_f64; 2];
        let mut negative = 0_f64;
        let mut convergence = 0_f64;
        for tap in [Tap::Ramp, Tap::Pulse(0.32), Tap::SineJunction] {
            for fraction in [0.1, 0.47, 0.86, 1.5] {
                for slave in [0.31, 0.81, 0.987] {
                    let scene = Scene {
                        master: 1. - fraction * MASTER_HZ * path.substep_seconds,
                        slave,
                        tap,
                        seconds: path.substep_seconds,
                    };
                    let expected = reference(scene, 8192);
                    let coarse = reference(scene, 4096);
                    convergence = convergence.max(errors(coarse, expected)[0]);
                    let actual = errors(simulate::<true>(scene, &path), expected);
                    negative = negative.max(errors(simulate::<false>(scene, &path), expected)[0]);
                    for (peak, error) in worst.iter_mut().zip(actual) {
                        assert!(error.is_finite());
                        *peak = peak.max(error);
                    }
                }
            }
        }
        println!(
            "{rate} Hz pitch {:.6} mV, phase {:.8} cycles, uncorrected {:.6} mV, reference change {:.6} mV",
            worst[0] * 1e3,
            worst[1],
            negative * 1e3,
            convergence * 1e3
        );
        assert!(convergence < 0.00005);
        assert!(worst[0] < 0.002 && worst[1] < 0.001 && worst[0] < negative);
    }
}
