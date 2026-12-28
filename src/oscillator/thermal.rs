//! Temperature-dependent pitch conversion on the JP-8 module board.
//! Time constants and residuals describe a reproducible test instrument.
//! See docs/vco/thermal_and_reset.md for the unmeasured quantities.
use super::integrator::{CAPACITANCE_FARADS, RESET_VOLTS};
use super::pitch::REFERENCE_VOLTS;
use crate::parameters::*;

const REFERENCE_KELVIN: f64 = 298.15;
// R9A/R61A set the reference collector current with a virtual ground.
const REFERENCE_CURRENT_AMPS: f64 = 13. / 470_000.;
const EQUAL_CURRENT_HZ: f64 = REFERENCE_CURRENT_AMPS / (CAPACITANCE_FARADS * RESET_VOLTS);

// Signed, zero-mean scenario in A..H order. One step is 1/15 of the knob.
const RESIDUAL_STEPS: [[i8; 2]; 8] = [
    [-9, 3],
    [5, 11],
    [-1, -13],
    [15, -7],
    [1, 9],
    [-15, -5],
    [13, -3],
    [-11, 7],
];

fn divider_gain(sensor_rise: f64) -> f64 {
    let thermistor_ohms = 1000. * (1. + 0.007 * sensor_rise);
    let branch_ohms = 390. + thermistor_ohms;
    let shunt_ohms = 3300. * branch_ohms / (3300. + branch_ohms);
    shunt_ohms / (10_000. + shunt_ohms)
}

fn slope_change(die_rise: f64, sensor_rise: f64) -> f64 {
    divider_gain(sensor_rise) / divider_gain(0.)
        * (REFERENCE_KELVIN / (REFERENCE_KELVIN + die_rise))
        - 1.
}

#[derive(Clone, Copy, Default)]
pub(crate) struct PitchDrift {
    slope_change: f64,
    intercept_change: f64,
    residual: f64,
}

impl PitchDrift {
    pub(crate) fn apply(self, volts: f64) -> f64 {
        self.for_tuning(volts) + self.residual
    }

    // Spread is specified as the residual after tuning.
    pub(super) fn for_tuning(self, volts: f64) -> f64 {
        volts + self.slope_change * volts + self.intercept_change
    }
}

#[derive(Clone, Copy)]
struct ContactResponse {
    change: f64,
    coupling: f64,
}

struct PackageResponse {
    change: f64,
    contacts: [ContactResponse; 2],
}

pub(crate) struct ThermalCoefficients {
    packages: [PackageResponse; 8],
    target_rise: f64,
    residual_step: f64,
    pivot_volts: f64,
}

impl ThermalCoefficients {
    pub(crate) fn new(parameters: &Parameters, seconds: f64) -> Self {
        let packages = std::array::from_fn(|index| {
            // Illustrative spread around a five-minute die time constant.
            let die_seconds = [300., 285., 315., 295., 305., 280., 320., 290.][index];
            let change = -(-seconds / die_seconds).exp_m1();
            let contacts = std::array::from_fn(|side| {
                let sensor_seconds = if (index + side).is_multiple_of(2) {
                    4.
                } else {
                    6.
                };
                let sensor_change = -(-seconds / sensor_seconds).exp_m1();
                // Exact cascade of two poles driven by a constant ambient target.
                let coupling =
                    (sensor_change - change) * die_seconds / (die_seconds - sensor_seconds);
                ContactResponse {
                    change: sensor_change,
                    coupling,
                }
            });
            PackageResponse { change, contacts }
        });
        Self {
            packages,
            target_rise: parameters[THERMAL_RISE_CELSIUS].into(),
            residual_step: f64::from(parameters[TUNING_SPREAD_CENTS]) / (15. * 1200.),
            pivot_volts: REFERENCE_VOLTS
                + (EQUAL_CURRENT_HZ / f64::from(parameters[MASTER_TUNE_HZ])).log2(),
        }
    }
}

#[derive(Clone, Copy, Default)]
struct TransistorArray {
    die_rise: f64,
    sensor_rise: [f64; 2],
}

#[derive(Clone, Copy, Default)]
pub(crate) struct ThermalBank {
    arrays: [TransistorArray; 8],
}

impl ThermalBank {
    pub(crate) fn advance(&mut self, coefficients: &ThermalCoefficients) -> [[PitchDrift; 2]; 8] {
        let target = coefficients.target_rise;
        let mut drifts = [[PitchDrift::default(); 2]; 8];
        if target == 0. && self.arrays[0].die_rise == 0. && coefficients.residual_step == 0. {
            return drifts;
        }
        for (index, array) in self.arrays.iter_mut().enumerate() {
            let response = &coefficients.packages[index];
            let previous_error = array.die_rise - target;
            array.die_rise -= previous_error * response.change;
            // Each pair of voices shares IC2 for VCO-1 and IC10 for VCO-2.
            let oscillator = index % 2;
            for (side, sensor) in array.sensor_rise.iter_mut().enumerate() {
                let voice = (index / 2) * 2 + side;
                let contact = response.contacts[side];
                *sensor += (target - *sensor) * contact.change + previous_error * contact.coupling;
                // Zero bypasses the thermal path while the board cools.
                let slope = if target == 0. {
                    0.
                } else {
                    slope_change(array.die_rise, *sensor)
                };
                let residual =
                    f64::from(RESIDUAL_STEPS[voice][oscillator]) * coefficients.residual_step;
                drifts[voice][oscillator] = PitchDrift {
                    slope_change: slope,
                    intercept_change: -slope * coefficients.pivot_volts,
                    residual,
                };
            }
        }
        drifts
    }
}

#[cfg(test)]
#[path = "thermal_tests.rs"]
mod tests;
