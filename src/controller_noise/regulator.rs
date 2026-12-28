//! Revised IC3 gain loop. The detector sees the BA662 buffer before C86.
use super::{TICK_SECONDS, diodes::charge_resistor_volts};

const DETECTOR_FARADS: f64 = 10e-6;
const CHARGE: f64 = TICK_SECONDS / (39e3 * DETECTOR_FARADS);
const BLEED: f64 = TICK_SECONDS / (1e6 * DETECTOR_FARADS);
// Approximate equilibrium of the half-wave detector for the nominal IC3 RMS.
const OPERATING_VOLTS: f64 = -0.86212;

pub(super) struct Regulator {
    detector_volts: f64,
}

impl Default for Regulator {
    fn default() -> Self {
        Self {
            detector_volts: OPERATING_VOLTS,
        }
    }
}

impl Regulator {
    pub(super) fn amplify(&mut self, input_volts: f64) -> f64 {
        // Local approximation of the TR33 / R33 bias current and OTA gain.
        // The slope and compliance are estimates, not a transistor curve fit.
        let gain = (1. + 4. * (OPERATING_VOLTS - self.detector_volts)).clamp(0., 6.);
        let buffer = (gain * input_volts).clamp(-12., 12.);
        let forward = charge_resistor_volts(buffer - self.detector_volts);
        self.detector_volts += CHARGE * forward - BLEED * (self.detector_volts + 15.);
        buffer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c90_bleeds_to_negative_supply_and_only_charges_on_forward_excursions() {
        let mut regulator = Regulator::default();
        for _ in 0..19200 {
            regulator.amplify(-3.);
        }
        let expected = -15. + (OPERATING_VOLTS + 15.) * (-0.1_f64 / 10.).exp();
        assert!((regulator.detector_volts - expected).abs() < 1e-7);
        let before = regulator.detector_volts;
        let output = regulator.amplify(2.);
        let delta = charge_resistor_volts(output - before) * CHARGE - BLEED * (before + 15.);
        assert!((regulator.detector_volts - before - delta).abs() < 1e-14);
    }
}
