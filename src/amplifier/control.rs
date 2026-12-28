//! Later module controller, sheet 36. IC13 conditions the LFO before
//! the four-position switch. IC12 then drives the shared LM-39 line.
use super::AmplifierControllerCalibration;
use crate::{
    bipolar::{THERMAL_PAIR_VOLTS, pair_current},
    parameters::*,
};

include!(concat!(env!("OUT_DIR"), "/amplifier_bias.rs"));

pub(super) fn lookup(table: &[f64], address: f64) -> f64 {
    let address = address.clamp(0., (table.len() - 1) as f64);
    let left = (address as usize).min(table.len() - 2);
    table[left] + (address - left as f64) * (table[left + 1] - table[left])
}

#[derive(Clone, Copy)]
pub(crate) struct ControllerRates {
    seconds: f64,
    subdivisions: usize,
    feedback_step: f64,
}

impl ControllerRates {
    pub fn new(seconds: f64) -> Self {
        // Forward conduction shortens the 180 µs R118/C97 time constant.
        let subdivisions = (seconds * 216000.).ceil().max(1.) as usize;
        Self {
            seconds,
            subdivisions,
            feedback_step: seconds / (subdivisions as f64 * 120e3 * 1.5e-9),
        }
    }
}

#[derive(Default)]
pub(crate) struct Controller {
    pub calibration: AmplifierControllerCalibration,
    position: Option<f64>,
    diode_volts: f64,
}

/// Common IC34 differential current fraction. TR25 supplies the per-voice bias.
#[derive(Clone, Copy, Default)]
pub(crate) struct Level(pub(super) f64);

impl Level {
    pub(super) fn from_lm39(volts: f64) -> Self {
        Self(pair_current(volts * 470. / (100470. * THERMAL_PAIR_VOLTS)))
    }
}

impl Controller {
    pub fn reset_signal(&self) -> Self {
        Self {
            calibration: self.calibration,
            ..Self::default()
        }
    }

    // Solve C14 in equivalent steady command units. TR17 emitter resistance
    // changes along the trajectory, especially near mute.
    fn position(&mut self, target: f64, seconds: f64) -> f64 {
        let position = self.position.get_or_insert(target);
        let error = target - *position;
        // Reach exact endpoints after settling, including a full mute.
        if error.abs() < 1e-11 {
            *position = target;
        } else {
            let rate = |value| lookup(&LEVEL_RATES, 512. * value);
            let middle = *position + 0.5 * seconds * error * rate(*position);
            *position += seconds * (target - middle) * rate(middle);
        }
        *position
    }

    // Integrate the D15 voltage (the negative of IC13 pin 1). The capacitor,
    // conducting diode and R118 all share the same two terminals.
    pub(super) fn condition_lfo(&mut self, rates: ControllerRates, lfo: f32) -> f64 {
        let input = self.calibration.lfo_peak_volts * f64::from(lfo) * 120. / 390.;
        let change = |v: f64| {
            let feedback = lookup(&DIODE_FEEDBACK, 800. + 500. * v);
            rates.feedback_step * (input - v - feedback)
        };
        let mut volts = self.diode_volts;
        for _ in 0..rates.subdivisions {
            let first = change(volts);
            let second = change(volts + 0.5 * first);
            let third = change(volts + 0.5 * second);
            let fourth = change(volts + third);
            volts += (first + 2. * second + 2. * third + fourth) / 6.;
        }
        self.diode_volts = volts;
        -volts
    }

    pub fn advance(&mut self, parameters: &Parameters, rates: ControllerRates, lfo: f32) -> Level {
        let position = self.position(f64::from(parameters[VCA_LEVEL]), rates.seconds);
        let amps = lookup(&LEVEL_AMPS, position * 512.);
        let volts = self.condition_lfo(rates, lfo);
        Level::from_lm39(self.calibration.output_volts(
            position,
            amps,
            volts,
            parameters[VCA_LFO_MODULATION] as usize,
        ))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct EnvelopeBias {
    inverse_ohms: f64,
    translation_volts: f64,
}

impl EnvelopeBias {
    pub fn new(trim_ohms: f64) -> Self {
        let resistance = 56e3 + trim_ohms;
        Self {
            inverse_ohms: resistance.recip(),
            translation_volts: THERMAL_VOLTS * (resistance / MIDPOINT_OHMS).ln(),
        }
    }

    pub fn amps(self, envelope: f32) -> f64 {
        if envelope <= 0. {
            return 0.;
        }
        let volts = 10. * f64::from(envelope) + self.translation_volts;
        lookup(&EMITTER_DRIVE, 100. * volts) * self.inverse_ohms
    }
}
