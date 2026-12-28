//! JP-8 VCA, late controller and voice boards. The nonlinear amplifier
//! follows the selected VCF coupling capacitor at the internal audio rate.
mod calibration;
pub use calibration::AmplifierCalibration;
mod control;
mod controller_calibration;
pub use controller_calibration::AmplifierControllerCalibration;
mod output;
use crate::{bipolar::pair_current, filter::OUTPUT_VOLTS_PER_UNIT, oscillator::SUBSTEPS};
pub(crate) use control::{Controller, ControllerRates, Level};
pub(crate) use output::OutputRates;

// Service adjustment 18 for the fixed R212 controller, TP6 loaded.
const NOMINAL_LEVEL_TRIM_OHMS: f64 = 30_608.;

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
        let target =
            self.calibration.current_ratio * level.0 * self.calibration.envelope.amps(envelope);
        // IC34 controls IC28 through TR30. Interpolate the bias over
        // the same four substeps as the oscillator and filter.
        let start = self.previous_amps;
        self.previous_amps = target;
        let increment = (target - start) / SUBSTEPS as f64;
        let scale = self.calibration.inverse_scale;
        let drive_scale = OUTPUT_VOLTS_PER_UNIT * 470. / 100470. * scale;
        let offset = self.calibration.offset_volts * scale;
        std::array::from_fn(|index| {
            let bias = start + (index + 1) as f64 * increment;
            let drive = selected[index] * drive_scale - offset;
            let amps = bias * pair_current(drive);
            self.output.advance(amps, rates)
        })
    }
}

#[cfg(test)]
mod calibration_tests;
#[cfg(test)]
mod controller_tests;
#[cfg(test)]
mod processor_tests;
#[cfg(test)]
mod response_tests;
#[cfg(test)]
mod tests;
