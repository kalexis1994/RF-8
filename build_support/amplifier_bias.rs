//! Grounded-base PNPs on the module controller (TR17) and voice (TR25A).
use crate::emitter::{THERMAL_VOLTS, emitter_current};

const LEVEL_SOURCE: f64 = 22e3;
const PULL_UP: f64 = 560e3;
const SERIES: f64 = 10e3;
const MIDPOINT_OHMS: f64 = 56e3 + 47e3 / 2.;

fn controller_amps(command: f64) -> f64 {
    let source = (command * PULL_UP + 15. * LEVEL_SOURCE) / (PULL_UP + LEVEL_SOURCE);
    let resistance = LEVEL_SOURCE * PULL_UP / (LEVEL_SOURCE + PULL_UP) + SERIES;
    emitter_current(|drop| (source - drop) / resistance)
}

// D15, 1S2473. Reuse the low-current device readings documented for
// the oscillator. Tabulate R118 * I(V) from -1.6 V to +0.448 V.
fn feedback_volts() -> [f64; 1025] {
    let slope = (0.455890 - 0.355913) / (32.9802_f64 / 4.45257).ln();
    let leakage = 4.45257e-6 / (0.355913 / slope).exp_m1();
    std::array::from_fn(|index| {
        let volts = (index as f64 - 800.) * 0.002;
        120e3 * leakage * (volts / slope).exp_m1()
    })
}

pub fn tables() -> String {
    let idle = controller_amps(0.);
    let level: [f64; 513] =
        std::array::from_fn(|index| controller_amps(5. * index as f64 / 512.) - idle);
    // Variable small-signal load of TR17 on C14, tabulated against
    // the command that would hold the capacitor at its current voltage.
    let rates = level.map(|amps| {
        let dynamic_ohms = THERMAL_VOLTS / (idle + amps);
        (1. / LEVEL_SOURCE + 1. / PULL_UP + 1. / (SERIES + dynamic_ohms)) / 0.47e-6
    });
    let diode_feedback = feedback_volts();
    // Store I * R over 0..10.02 V. The extra range accommodates the
    // logarithmic voltage translation for the largest VR18 resistance.
    let emitter_drive: [f64; 1003] = std::array::from_fn(|index| {
        let volts = index as f64 * 0.01;
        MIDPOINT_OHMS * emitter_current(|drop| (volts - drop) / MIDPOINT_OHMS)
    });
    format!(
        "static LEVEL_RATES: [f64; 513] = {rates:?};\nstatic DIODE_FEEDBACK: [f64; 1025] = {diode_feedback:?};\nconst THERMAL_VOLTS: f64 = {THERMAL_VOLTS:?};\nconst MIDPOINT_OHMS: f64 = {MIDPOINT_OHMS:?};\nstatic LEVEL_AMPS: [f64; 513] = {level:?};\nstatic EMITTER_DRIVE: [f64; 1003] = {emitter_drive:?};"
    )
}
