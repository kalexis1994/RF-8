//! JP-8 module controller and module board, service sheets 36 and 12.
//! Solve the emitter nodes offline. The audio thread only interpolates.
use std::fmt::Write;

const FULL_SCALE_VOLTS: f64 = 5.;
const THERMAL_VOLTS: f64 = 8.617_333_262e-5 * 298.15;
const VOICES_PER_CONTROLLER: f64 = 4.;
const CONTROLLER_OHMS: f64 = 10e3;
const HIGH_PASS_BRANCH_OHMS: f64 = 22e3;
const LOADED_OHMS: f64 = HIGH_PASS_BRANCH_OHMS + VOICES_PER_CONTROLLER * CONTROLLER_OHMS;
const RESONANCE_OHMS: f64 = 15e3 + 5e3; // VR14 at mid travel before endpoint calibration.

// Approximate alpha as one. Assume 600 mV at 100 microamps at room temperature.
fn emitter_current(available: impl Fn(f64) -> f64) -> f64 {
    let mut low = 0.;
    let mut high = 1.;
    for _ in 0..52 {
        let volts = 0.5 * (low + high);
        let current = 100e-6 * ((volts - 0.6) / THERMAL_VOLTS).exp();
        if current < available(volts) {
            low = volts;
        } else {
            high = volts;
        }
    }
    available(high).max(0.)
}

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
