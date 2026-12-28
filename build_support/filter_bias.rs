//! JP-8 module controller and module board, service sheets 36 and 12.
//! Solve the emitter nodes offline. The audio thread only interpolates.
use crate::emitter::emitter_current;
use std::fmt::Write;

const FULL_SCALE_VOLTS: f64 = 5.;

const VOICES_PER_CONTROLLER: f64 = 4.;
const CONTROLLER_OHMS: f64 = 10e3;
const HIGH_PASS_BRANCH_OHMS: f64 = 22e3;
const LOADED_OHMS: f64 = HIGH_PASS_BRANCH_OHMS + VOICES_PER_CONTROLLER * CONTROLLER_OHMS;
const RESONANCE_OHMS: f64 = 15e3 + 5e3; // VR14 at mid travel before endpoint calibration.

fn highpass_amps(volts: f64) -> f64 {
    emitter_current(|base_drop| (volts - base_drop) / LOADED_OHMS + (15. - base_drop) / 1e6)
}

fn resonance_amps(volts: f64) -> f64 {
    emitter_current(|base_drop| (volts - base_drop) / RESONANCE_OHMS)
}

pub fn write_tables(output: &mut String) {
    let pedestal = highpass_amps(0.);
    let maximum = resonance_amps(FULL_SCALE_VOLTS);
    let table: [[f64; 2]; 257] = std::array::from_fn(|index| {
        let volts = index as f64 * FULL_SCALE_VOLTS / 256.;
        [
            highpass_amps(volts) - pedestal,
            resonance_amps(volts) / maximum,
        ]
    });
    let seconds = CONTROLLER_OHMS * 1e-6 * HIGH_PASS_BRANCH_OHMS / LOADED_OHMS;
    writeln!(output, "const HIGH_PASS_SECONDS: f64 = {seconds:?};").unwrap();
    writeln!(output, "static BIAS: [[f64; 2]; 257] = {table:?};").unwrap();
}
