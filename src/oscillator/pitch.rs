use super::integrator::{CAPACITANCE_FARADS, RESET_VOLTS};
use crate::parameters::*;

pub const SUBSTEPS: usize = 4;
pub const REFERENCE_VOLTS: f64 = 4.75;
pub const PITCH_STEP_VOLTS: f64 = 10. / 16384.;
pub const INPUT_TIME_CONSTANT: f64 = 20_000. * 10e-9;
// Service section 11. C2 is nine semitones below the 442 Hz reference.
pub const MINIMUM_DUTY: f64 = 30e-6 * 442. * 0.594_603_557_501_360_5;

pub fn charging_current(frequency_hz: f64) -> f64 {
    CAPACITANCE_FARADS * RESET_VOLTS * frequency_hz
}

/// One volt per octave. The pitch DAC handles note plus range. Fine tune,
/// performance modulation and the oscillator's calibration follow the DAC.
pub fn key_voltage(midi_key: u8, range_semitones: f64) -> f64 {
    let key_number = midi_key as f64 - 36. + 12. + range_semitones;
    let volts = 8. - (84. - key_number) / 12.;
    if !(0.0..10.0).contains(&volts) {
        return volts;
    }
    (volts / PITCH_STEP_VOLTS).round().min(16383.) * PITCH_STEP_VOLTS
}

pub fn frequency_hz(volts: f64, reference_hz: f64) -> f64 {
    reference_hz * (volts - REFERENCE_VOLTS).exp2()
}

#[derive(Clone, Copy)]
pub struct PitchPath {
    pub substep_seconds: f64,
    pub settling_fraction: f64,
    pub shaper_fraction: f64,
    pub cross_gain: f64,
    pub reference_hz: f64,
    pub fine_volts: f64,
}

impl PitchPath {
    pub fn new(parameters: &Parameters, sample_rate_hz: f32) -> Self {
        let seconds = 1. / (SUBSTEPS as f64 * sample_rate_hz as f64);
        Self {
            substep_seconds: seconds,
            settling_fraction: 1. - (-seconds / INPUT_TIME_CONSTANT).exp(),
            shaper_fraction: 1. - (-seconds / (100_000. * 100e-12)).exp(),
            // Section 10 sets a three-octave rise at half travel and 10 V.
            cross_gain: 3. / (0.5 * RESET_VOLTS) * parameters[CROSS_MODULATION] as f64,
            reference_hz: parameters[MASTER_TUNE_HZ] as f64,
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
