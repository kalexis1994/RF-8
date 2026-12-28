//! The 8-bit voltage is linear. The PNP bias current after the hold is not.
use super::ScanCalibration;
use crate::parameters::*;

include!(concat!(env!("OUT_DIR"), "/modulation_depth.rs"));

const STEP_VOLTS: f64 = 5. / 256.;

fn current(curve: &[f64; 256], volts: f64) -> f64 {
    let code = (volts / STEP_VOLTS).clamp(0., 255.);
    let index = (code as usize).min(254);
    curve[index] + (curve[index + 1] - curve[index]) * (code - index as f64)
}

fn nearest_code(curve: &[f64; 256], gain: f64) -> usize {
    let upper = curve.partition_point(|&v| v < gain).min(255);
    if upper > 0 && gain - curve[upper - 1] < curve[upper] - gain {
        upper - 1
    } else {
        upper
    }
}

// An optional intermediate measurement leaves mute and the service span fixed.
#[derive(Default, Clone, Copy)]
pub(super) struct VibratoAnchor {
    nominal: f64,
    measured: f64,
}

fn remap(gain: f64, from: f64, to: f64) -> f64 {
    if from == to {
        gain
    } else if gain <= from {
        gain * to / from
    } else {
        to + (gain - from) * (1. - to) / (1. - from)
    }
}

impl ScanCalibration {
    /// Effective square-wave peak at a known module DAC code after VR6 adjustment.
    /// Keep the endpoints at 0 and 12 semitones. Reject ill-conditioned anchors.
    pub fn with_vibrato_anchor(mut self, code: u8, semitones: f64) -> Option<Self> {
        let nominal = VIBRATO[code as usize];
        let measured = semitones / 12.;
        if !(0.0001..=0.99).contains(&nominal)
            || !(0.5..=2.).contains(&(measured / nominal))
            || !(0.5..=2.).contains(&((1. - measured) / (1. - nominal)))
        {
            return None;
        }
        self.vibrato_anchor = VibratoAnchor { nominal, measured };
        Some(self)
    }

    /// Nearest command in output space, before any converter errors.
    pub fn vibrato_code(&self, semitones: f64) -> Option<u8> {
        if !(0.0..=12.).contains(&semitones) {
            return None;
        }
        let anchor = self.vibrato_anchor;
        let gain = remap(semitones / 12., anchor.measured, anchor.nominal);
        Some(nearest_code(&VIBRATO, gain) as u8)
    }

    /// Effective depth after settling at a given PWM slider code.
    pub fn pwm_gain(code: u8) -> f64 {
        PWM[code as usize]
    }

    /// Convert an effective span to the closest available slider command.
    pub fn pwm_code(gain: f64) -> Option<u8> {
        (0.0..=1.)
            .contains(&gain)
            .then(|| nearest_code(&PWM, gain) as u8)
    }

    pub(super) fn command_volts(&self, index: usize, value: f32) -> f64 {
        match index {
            VIBRATO_DEPTH => f64::from(self.vibrato_code(value.into()).unwrap_or(0)) * STEP_VOLTS,
            PULSE_WIDTH => {
                nearest_code(&PWM, (0.5 - f64::from(value)).abs() / crate::PWM_SPAN) as f64
                    * STEP_VOLTS
            }
            _ => super::panel::dac_volts(index, value),
        }
    }

    pub(super) fn depth(&self, index: usize, volts: f64, setting: f32) -> f32 {
        let anchor = self.vibrato_anchor;
        match index {
            VIBRATO_DEPTH => {
                (12. * remap(current(&VIBRATO, volts), anchor.nominal, anchor.measured)) as f32
            }
            PULSE_WIDTH_MODULATION => current(&PWM, volts) as f32,
            PULSE_WIDTH => {
                let direction = if setting > 0.5 { 1. } else { -1. };
                (0.5 + direction * crate::PWM_SPAN * current(&PWM, volts)) as f32
            }
            _ => super::panel::decode(index, volts, setting),
        }
    }
}
