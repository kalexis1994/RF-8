use super::integrator::{CAPACITANCE_FARADS, RESET_VOLTS};
use crate::parameters::*;
use crate::rc_feedback::RcFeedback;

pub const SUBSTEPS: usize = 4;
pub const REFERENCE_VOLTS: f64 = 4.75;

pub const INPUT_TIME_CONSTANT: f64 = 20_000. * 10e-9;
// Service section 11. C2 is nine semitones below the 442 Hz reference.
pub const MINIMUM_DUTY: f64 = 30e-6 * 442. * 0.594_603_557_501_360_5;

pub fn charging_current(frequency_hz: f64) -> f64 {
    CAPACITANCE_FARADS * RESET_VOLTS * frequency_hz
}

// Module controller p. 36. TR1 off feeds +13 V through R12 and R11 to
// the IC1 summing node. R8 sets the feedback gain. LOW uses key zero
// plus footage, with a user trim referenced to A440 at 8 feet.
const LOW_SHIFT_VOLTS: f64 = 13. * 47e3 / (100e3 + 100e3);
fn low_range_offset(parameters: &Parameters) -> f64 {
    let nominal = frequency_hz(2. - LOW_SHIFT_VOLTS, 440.);
    let setting = f64::from(parameters[LOW_BASE_HZ]);
    // Within half a panel step the circuit sets the offset. An explicit
    // override instead calibrates the actual quantized 8-foot key to Hz.
    let trim = if (setting - nominal).abs() < 0.005 {
        0.
    } else {
        let reference = frequency_hz(
            super::OscillatorCalibration::default().key_voltage(36, 0.) - LOW_SHIFT_VOLTS,
            440.,
        );
        (setting / reference).log2()
    };
    trim - LOW_SHIFT_VOLTS
}

pub fn frequency_hz(volts: f64, reference_hz: f64) -> f64 {
    reference_hz * (volts - REFERENCE_VOLTS).exp2()
}

#[derive(Clone, Copy)]
pub struct PitchPath {
    pub substep_seconds: f64,
    pub settling_fraction: f64,
    pub sine_feedback: RcFeedback,
    pub triangle_feedback: RcFeedback,
    pub low_offset_volts: f64,
    pub cross_gain: f64,
    pub reference_hz: f64,
    pub fine_volts: f64,
    pub flyback_seconds: f64,
}

impl PitchPath {
    pub(crate) fn set_depths(&mut self, parameters: &Parameters) {
        self.cross_gain = 3. / (0.5 * RESET_VOLTS) * f64::from(parameters[CROSS_MODULATION]);
        self.fine_volts = f64::from(parameters[OSCILLATOR_TWO_CENTS]) / 1200.;
    }
    pub fn new(parameters: &Parameters, sample_rate_hz: f32) -> Self {
        let seconds = 1. / (SUBSTEPS as f64 * sample_rate_hz as f64);
        Self {
            substep_seconds: seconds,
            settling_fraction: 1. - (-seconds / INPUT_TIME_CONSTANT).exp(),
            sine_feedback: RcFeedback::new(seconds, 100e3, 100e-12),
            triangle_feedback: RcFeedback::new(seconds, 10e3, 100e-12),
            low_offset_volts: low_range_offset(parameters),
            // Section 10 sets a three-octave rise at half travel and 10 V.
            cross_gain: 3. / (0.5 * RESET_VOLTS) * parameters[CROSS_MODULATION] as f64,
            reference_hz: parameters[MASTER_TUNE_HZ] as f64,
            flyback_seconds: f64::from(parameters[FLYBACK_MICROSECONDS]) * 1e-6,
            fine_volts: parameters[OSCILLATOR_TWO_CENTS] as f64 / 1200.,
        }
    }
}

#[derive(Default, Clone, Copy)]
pub struct PitchMemory {
    pub volts: f64,
    initialized: bool,
}
impl PitchMemory {
    pub fn advance(&mut self, target: f64, fraction: f64) -> f64 {
        if !self.initialized {
            self.volts = target;
            self.initialized = true;
        }
        let initial = self.volts;
        self.volts += (target - self.volts) * fraction;
        (initial + self.volts) * 0.5
    }
}
