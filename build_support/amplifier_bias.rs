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

pub fn tables() -> String {
    let idle = controller_amps(0.);
    let level: [f64; 513] =
        std::array::from_fn(|index| controller_amps(5. * index as f64 / 512.) - idle);
    let seconds = 0.47e-6 / (1. / LEVEL_SOURCE + 1. / PULL_UP + 1. / SERIES);
    // Store I * R over 0..10.02 V. The extra range accommodates the
    // logarithmic voltage translation for the largest VR18 resistance.
    let emitter_drive: [f64; 1003] = std::array::from_fn(|index| {
        let volts = index as f64 * 0.01;
        MIDPOINT_OHMS * emitter_current(|drop| (volts - drop) / MIDPOINT_OHMS)
    });
    format!(
        "const LEVEL_SECONDS: f64 = {seconds:?};\nconst THERMAL_VOLTS: f64 = {THERMAL_VOLTS:?};\nconst MIDPOINT_OHMS: f64 = {MIDPOINT_OHMS:?};\nstatic LEVEL_AMPS: [f64; 513] = {level:?};\nstatic EMITTER_DRIVE: [f64; 1003] = {emitter_drive:?};"
    )
}
