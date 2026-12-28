//! Late controller, sheet 36. Resolve the nonlinear networks off the audio thread.
use crate::{
    emitter::{THERMAL_VOLTS, emitter_current},
    switching_diode::current_amps,
};

fn sine_send_volts(triangle_volts: f64) -> f64 {
    // R56 feeds R49 in parallel with antiparallel D9 and D10.
    let (mut low, mut high) = (0., triangle_volts);
    for _ in 0..48 {
        let node = 0.5 * (low + high);
        let demand = node / 15e3 + current_amps(node) - current_amps(-node);
        if demand > (triangle_volts - node) / 100e3 {
            high = node;
        } else {
            low = node;
        }
    }
    high * (1. + 56. / 4.7) * 100. / (47. + 47.)
}

// Reduced IC17/C20 discharge after the TR27 reset pulse. The effective
// reset voltage and the TR23 turn-on criterion are calibration assumptions.
fn delay_gain(progress: f64) -> f64 {
    let reset = 10.;
    let onset = -0.6;
    let equilibrium = -15. * 151. / (15. + 100. + 1.);
    let span = 151. * 2. * THERMAL_VOLTS;
    let charge = |volts: f64| ((volts - equilibrium) / span).sinh();
    let attenuation = (charge(onset) / charge(reset)).powf(progress);
    let tp8 = equilibrium + span * (charge(reset) * attenuation).asinh();
    let drive = emitter_current(|drop| (-tp8 - drop) / 47e3);
    // Effective LM-26 load. Ignore downstream input currents.
    let conductance = 1. / 120e3 + 1. / 390e3 + 2. / 271e3;
    let differential = 5. * 470. / (68e3 + 470.);
    let nominal_current = 5. * conductance / (differential / (2. * THERMAL_VOLTS)).tanh();
    (drive / nominal_current).min(1.)
}

pub fn tables() -> String {
    let sine: [f64; 1025] = std::array::from_fn(|index| sine_send_volts(5. * index as f64 / 1024.));
    let delay: [f64; 1025] = std::array::from_fn(|index| delay_gain(index as f64 / 512.));
    format!("static SINE_VOLTS: [f64;1025] = {sine:?};\nstatic DELAY_GAIN: [f64;1025] = {delay:?};")
}
