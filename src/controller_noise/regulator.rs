//! Sheet 36. R34 feeds the IC3 buffer back to the inverting input.
//! The separate C90 detector controls the transconductance through TR33.
use super::{TICK_SECONDS, diodes::charge_resistor_volts};
use crate::bipolar::{THERMAL_PAIR_VOLTS, pair_current};

const LOAD_OHMS: f64 = 470e3;
const FEEDBACK_SECONDS: f64 = 100e3 * 10e-6;
const REFERENCE_VOLTS: f64 = -0.86212;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct GainControl {
    pub calibrated_bias_amps: Option<f64>,
    pub input_offset_volts: f64,
    pub buffer_offset_volts: f64,
    pub slope_per_volt: f64,
    pub seconds_per_farad: f64,
}

impl Default for GainControl {
    fn default() -> Self {
        Self {
            calibrated_bias_amps: None,
            input_offset_volts: 0.,
            buffer_offset_volts: 0.,
            slope_per_volt: 4.,
            seconds_per_farad: TICK_SECONDS / 10e-6,
        }
    }
}

pub(super) struct Regulator {
    detector_volts: f64,
    feedback_volts: f64,
}

impl Default for Regulator {
    fn default() -> Self {
        Self {
            detector_volts: REFERENCE_VOLTS,
            feedback_volts: 0.,
        }
    }
}

pub(super) fn nominal_bias_amps(voltage_gain: f64) -> f64 {
    voltage_gain * THERMAL_PAIR_VOLTS / LOAD_OHMS
}

impl Regulator {
    fn buffer(&mut self, input_volts: f64, bias_amps: f64, trim: GainControl) -> f64 {
        let differential = input_volts + trim.input_offset_volts - self.feedback_volts;
        let output_amps = bias_amps * pair_current(differential / THERMAL_PAIR_VOLTS);
        let buffer = (output_amps * LOAD_OHMS + trim.buffer_offset_volts).clamp(-12., 12.);
        // C6 sees the buffered output through R34. Its effective closed-loop
        // pole moves with the OTA current. Both capacitors use the same tick.
        self.feedback_volts += (buffer - self.feedback_volts) * (TICK_SECONDS / FEEDBACK_SECONDS);
        buffer
    }

    fn detect(&mut self, buffer: f64, trim: GainControl) {
        let charge_amps = charge_resistor_volts(buffer - self.detector_volts) / 39e3;
        let bleed_amps = (self.detector_volts + 15.) / 1e6;
        self.detector_volts += (charge_amps - bleed_amps) * trim.seconds_per_farad;
    }

    pub(super) fn amplify(
        &mut self,
        input_volts: f64,
        nominal_amps: f64,
        trim: GainControl,
    ) -> f64 {
        // Effective local control law. TR33's transfer is still unmeasured.
        let ratio = 1. + trim.slope_per_volt * (REFERENCE_VOLTS - self.detector_volts);
        let reference = trim.calibrated_bias_amps.unwrap_or(nominal_amps);
        let buffer = self.buffer(input_volts, reference * ratio.clamp(0., 6.), trim);
        self.detect(buffer, trim);
        buffer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c90_bleeds_to_negative_supply_and_only_charges_on_forward_excursions() {
        let mut regulator = Regulator::default();
        let trim = GainControl::default();
        for _ in 0..19200 {
            regulator.detect(-3., trim);
        }
        let expected = -15. + (REFERENCE_VOLTS + 15.) * (-0.1_f64 / 10.).exp();
        assert!((regulator.detector_volts - expected).abs() < 1e-7);
        let before = regulator.detector_volts;
        regulator.detect(2., trim);
        let delta = (charge_resistor_volts(2. - before) / 39e3 - (before + 15.) / 1e6)
            * TICK_SECONDS
            / 10e-6;
        assert!((regulator.detector_volts - before - delta).abs() < 1e-14);
    }

    #[test]
    fn c6_rejects_dc_at_a_rate_set_by_transconductance() {
        for gain in [215., 435., 870.] {
            let mut regulator = Regulator::default();
            let input = 1e-6;
            let trim = GainControl::default();
            let bias = nominal_bias_amps(gain);
            let samples = (FEEDBACK_SECONDS / ((1. + gain) * TICK_SECONDS)).round() as usize;
            for _ in 0..samples {
                regulator.buffer(input, bias, trim);
            }
            let output = regulator.buffer(input, bias, trim);
            let dc = input * gain / (1. + gain);
            let fraction = (output - dc) / (input * gain - dc);
            let reference =
                (-(samples as f64) * TICK_SECONDS * (1. + gain) / FEEDBACK_SECONDS).exp();
            assert!((fraction - reference).abs() < 0.001);
        }
    }

    #[test]
    fn measured_chip_offsets_settle_inside_the_feedback_loop() {
        let gain = 435.;
        for (input_offset_volts, buffer_offset_volts) in [(30e-6, -0.005), (250e-6, 0.025)] {
            let trim = GainControl {
                input_offset_volts,
                buffer_offset_volts,
                ..Default::default()
            };
            let mut regulator = Regulator::default();
            let bias = nominal_bias_amps(gain);
            let mut output = 0.;
            for _ in 0..19200 {
                output = regulator.buffer(0., bias, trim);
            }
            let expected = (gain * input_offset_volts + buffer_offset_volts) / (1. + gain);
            assert!((output - expected).abs() < 1e-10);
        }
    }
}
