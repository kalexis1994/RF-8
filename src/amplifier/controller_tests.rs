use super::{Controller, ControllerRates, controller_calibration::REFERENCE_VOLTS};
use crate::parameters::*;

#[test]
fn pedal_jack_bias_balances_two_controller_loads() {
    let pedal = REFERENCE_VOLTS * 101.;
    let supply = (15. - pedal) / 39e3;
    assert!((supply - pedal / 18e3 - 2. * REFERENCE_VOLTS / 1e3).abs() < 1e-16);
    println!("JK7 {pedal:.6} V, IC12 pin 3 {REFERENCE_VOLTS:.7} V");
}

// Independent current balance at C14. Solve TR17 directly at each
// reference instant and integrate the physical node in volts.
fn emitter_amps(node: f64) -> f64 {
    let mut low = 0.;
    let mut high = 0.001;
    for _ in 0..42 {
        let current: f64 = (high + low) * 0.5;
        let drop = 0.6 + 0.02569257912 * (current / 1e-4).ln();
        if drop + 10e3 * current < node {
            low = current;
        } else {
            high = current;
        }
    }
    high
}

#[test]
fn level_steps_track_the_loaded_capacitor_reference() {
    let mut low = 0.;
    let mut high = 1.;
    for _ in 0..40 {
        let trial = (low + high) * 0.5;
        if (15. - trial) / 560e3 - trial / 22e3 > emitter_amps(trial) {
            low = trial;
        } else {
            high = trial;
        }
    }
    let idle = emitter_amps(high);
    for rate in [8000, 48000, 96000] {
        let seconds = 1. / rate as f64;
        let mut node = high;
        let mut controller = Controller::default();
        let rates = ControllerRates::new(seconds);
        let mut parameters = FACTORY_PROGRAMS[0].1;
        parameters[VCA_LEVEL] = 0.;
        controller.advance(&parameters, rates, 0.);
        let mut worst = 0_f64;
        for target in [1., 0.25, 0.] {
            parameters[VCA_LEVEL] = target;
            for _ in 0..rate / 100 {
                let actual = controller.advance(&parameters, rates, 0.).0;
                let slope = |v| {
                    ((5. * target as f64 - v) / 22e3 + (15. - v) / 560e3 - emitter_amps(v))
                        / 0.47e-6
                };
                let dt = seconds / 8.;
                for _ in 0..8 {
                    node += dt * slope(node + 0.5 * dt * slope(node));
                }
                let lm39 = (emitter_amps(node) - idle)
                    * 100e3
                    * (0.03770423125_f64 / 0.05138515824).tanh();
                let reference = (lm39 * 470. / 100470. / 0.05138515824).tanh();
                worst = worst.max((actual - reference).abs());
            }
        }
        println!("C14 {rate} Hz, worst current fraction error {worst:.8}");
        assert!(worst < 0.001);
    }
}

#[test]
fn diode_charge_and_recovery_match_a_fine_exponential_reference() {
    let slope = (0.455890 - 0.355913) / (32.9802_f64 / 4.45257).ln();
    let leakage = 4.45257e-6 / (0.355913 / slope).exp_m1();
    for rate in [8000, 44100, 96000, 384000] {
        let rates = ControllerRates::new(1. / rate as f64);
        let mut controller = Controller::default();
        let mut reference = 0.;
        let mut worst = 0_f64;
        for input in [1., -1., 0.25, 0., -1., 1.] {
            let mut actual = 0.;
            for _ in 0..rate / 500 {
                actual = controller.condition_lfo(rates, input);
                let slope_at = |v: f64| {
                    (-5. * input as f64 / 390e3 - v / 120e3 + leakage * (-v / slope).exp_m1())
                        / 1.5e-9
                };
                let dt = 1. / (rate as f64 * 512.);
                for _ in 0..512 {
                    reference += dt * slope_at(reference + 0.5 * dt * slope_at(reference));
                }
                worst = worst.max((actual - reference).abs());
            }
            if rate == 44100 {
                println!("IC13 drive {input}, pin 1 {actual:.6} V");
            }
        }
        println!("IC13 {rate} Hz, max error {worst:.7} V");
        assert!(worst < 0.0001);
    }
}
