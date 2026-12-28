//! Panel A sheet 16, jack board sheet 19, later controller sheet 36.
use super::control::lookup;
use crate::bipolar::{THERMAL_PAIR_VOLTS, pair_current};

// JK7 normal contact through R2, R53 pull-up, two R108/R109 branches.
// R107 and R219 have no steady current with the external input open.
const PEDAL_VOLTS: f64 = 15. / (1. + 39e3 / 18e3 + 2. * 39e3 / (100e3 + 1e3));
pub(super) const REFERENCE_VOLTS: f64 = PEDAL_VOLTS * 1e3 / (100e3 + 1e3);

// Enabled paths include 47 kΩ. Disabled paths still shunt the node.
fn divider(shunt: f64, main: bool, auxiliary: u8) -> f64 {
    let enabled = (if main { 1. / 227e3 } else { 0. }) + auxiliary as f64 / 517e3;
    let grounded = (if main { 0. } else { 1. / 180e3 }) + (2 - auxiliary) as f64 / 470e3;
    enabled / (enabled + grounded + 1. / shunt)
}

/// Board measurements are independent of patch memory.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AmplifierControllerCalibration {
    pub(super) lfo_peak_volts: f64,
    dividers: [f64; 4],
    lm39_volts: Option<[f64; 9]>,
}

impl Default for AmplifierControllerCalibration {
    fn default() -> Self {
        Self::from_tremolo_network(330., 5.).unwrap()
    }
}

impl AmplifierControllerCalibration {
    /// R110 in ohms and symmetric peak voltage at the source side of R119.
    /// Bounds define the tested model domain, not component tolerances.
    pub fn from_tremolo_network(shunt_ohms: f64, lfo_peak_volts: f64) -> Option<Self> {
        if !(100.0..=1500.).contains(&shunt_ohms) || !(0.0..=5.).contains(&lfo_peak_volts) {
            return None;
        }
        let dividers = [(false, 0), (false, 1), (true, 0), (true, 2)]
            .map(|(main, auxiliary)| divider(shunt_ohms, main, auxiliary));
        Some(Self {
            lfo_peak_volts,
            dividers,
            lm39_volts: None,
        })
    }

    /// Supply settled LM-39 voltages with modulation off, every 1/8 of travel.
    /// Remove the mute pedestal before fitting to preserve silence at zero.
    pub fn with_lm39_sweep(mut self, volts: [f64; 9]) -> Option<Self> {
        if volts[0] != 0.
            || !(0.0..=15.).contains(&volts[8])
            || volts[8] == 0.
            || !volts.windows(2).all(|points| points[0] <= points[1])
        {
            return None;
        }
        self.lm39_volts = Some(volts);
        Some(self)
    }

    pub(super) fn output_volts(
        &self,
        position: f64,
        amps: f64,
        lfo_volts: f64,
        switch: usize,
    ) -> f64 {
        let modulation = lfo_volts * self.dividers[switch];
        let fraction = pair_current((REFERENCE_VOLTS - modulation) / THERMAL_PAIR_VOLTS);
        match &self.lm39_volts {
            None => 100e3 * amps * fraction,
            Some(curve) => {
                lookup(curve, position * 8.)
                    * (fraction / pair_current(REFERENCE_VOLTS / THERMAL_PAIR_VOLTS))
            }
        }
    }
}
