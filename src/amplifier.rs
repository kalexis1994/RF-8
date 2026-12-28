//! JP-8 VCA, late controller and voice boards. The nonlinear amplifier
//! follows the selected VCF coupling capacitor at the internal audio rate.
mod control;
mod output;
use crate::{
    bipolar::{THERMAL_PAIR_VOLTS, pair_current},
    filter::OUTPUT_VOLTS_PER_UNIT,
    oscillator::SUBSTEPS,
};
pub(crate) use control::{Controller, ControllerRates, Level};
pub(crate) use output::OutputRates;

// Service adjustment 18 for the fixed R212 controller, TP6 loaded.
const NOMINAL_LEVEL_TRIM_OHMS: f64 = 22_350.;

/// Physical VR17 and VR18 settings with IC28 input offset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AmplifierCalibration {
    envelope: control::EnvelopeBias,
    differential_offset: f64,
}

impl AmplifierCalibration {
    /// Wiper fraction runs from -15 V to +15 V. Offset is referred to
    /// IC28 pin 3 relative to pin 2. Bounds limit the simulation domain.
    pub fn from_trims(level_ohms: f64, balance: f64, input_offset_uv: f64) -> Option<Self> {
        if !(0.0..=47000.).contains(&level_ohms)
            || !(0.0..=1.).contains(&balance)
            || !(-2000.0..=2000.).contains(&input_offset_uv)
        {
            return None;
        }
        let wiper_ohms = 100e3 * balance * (1. - balance);
        let balance_volts = 15. * (2. * balance - 1.) * 470. / (4.7e6 + wiper_ohms + 470.);
        Some(Self {
            envelope: control::EnvelopeBias::new(level_ohms),
            differential_offset: (input_offset_uv * 1e-6 + balance_volts) / THERMAL_PAIR_VOLTS,
        })
    }
}

impl Default for AmplifierCalibration {
    fn default() -> Self {
        Self::from_trims(NOMINAL_LEVEL_TRIM_OHMS, 0.5, 0.).unwrap()
    }
}

#[derive(Default, Clone, Copy)]
pub(crate) struct Amplifier {
    pub calibration: AmplifierCalibration,
    previous_amps: f64,
    output: output::Output,
}

impl Amplifier {
    pub fn process(
        &mut self,
        selected: [f64; SUBSTEPS],
        envelope: f32,
        level: Level,
        rates: OutputRates,
    ) -> [f64; SUBSTEPS] {
        if self.previous_amps == 0. && (envelope == 0. || level.0 == 0.) && self.output.settled() {
            return [0.; SUBSTEPS];
        }
        let target = level.0 * self.calibration.envelope.amps(envelope);
        // IC34 controls IC28 through TR30. Interpolate the bias over
        // the same four substeps as the oscillator and filter.
        let start = self.previous_amps;
        self.previous_amps = target;
        let increment = (target - start) / SUBSTEPS as f64;
        const INPUT_SCALE: f64 = OUTPUT_VOLTS_PER_UNIT * 470. / (100470. * THERMAL_PAIR_VOLTS);
        std::array::from_fn(|index| {
            let bias = start + (index + 1) as f64 * increment;
            let drive = selected[index] * INPUT_SCALE - self.calibration.differential_offset;
            let amps = bias * pair_current(drive);
            self.output.advance(amps, rates)
        })
    }
}

#[cfg(test)]
mod processor_tests;
#[cfg(test)]
mod response_tests;
#[cfg(test)]
mod tests;
