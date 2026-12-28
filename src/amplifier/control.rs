//! Later module controller, sheet 36. IC13 conditions the LFO before
//! the four-position switch. IC12 then drives the shared LM-39 line.
use crate::{
    bipolar::{THERMAL_PAIR_VOLTS, pair_current},
    parameters::*,
};

include!(concat!(env!("OUT_DIR"), "/amplifier_bias.rs"));

fn lookup(table: &[f64], address: f64) -> f64 {
    let address = address.clamp(0., (table.len() - 1) as f64);
    let left = (address as usize).min(table.len() - 2);
    table[left] + (address - left as f64) * (table[left + 1] - table[left])
}

#[derive(Clone, Copy)]
pub(crate) struct ControllerRates {
    level_change: f64,
    lfo_change: f64,
}

impl ControllerRates {
    pub fn new(seconds: f64) -> Self {
        Self {
            level_change: -(-seconds / LEVEL_SECONDS).exp_m1(),
            lfo_change: -(-seconds / (120e3 * 1.5e-9)).exp_m1(),
        }
    }
}

// An enabled branch passes through 47 kΩ. A grounded switch leaves
// its downstream resistor in parallel with the IC12 input shunt.
const fn divider(main: bool, auxiliary: u8) -> f64 {
    let enabled = (if main { 1. / 227e3 } else { 0. }) + auxiliary as f64 / 517e3;
    let grounded = (if main { 0. } else { 1. / 180e3 }) + (2 - auxiliary) as f64 / 470e3;
    enabled / (enabled + grounded + 1. / 330.)
}

const LFO_DIVIDERS: [f64; 4] = [
    divider(false, 0),
    divider(false, 1),
    divider(true, 0),
    divider(true, 2),
];
// Estimated unpedalled IC12 differential voltage, before the VR18 adjustment.
const REFERENCE_VOLTS: f64 = 0.031;

#[derive(Default)]
pub(crate) struct Controller {
    level: Option<f64>,
    lfo_volts: f64,
}

/// Common IC34 differential current fraction. TR25 supplies the per-voice bias.
#[derive(Clone, Copy, Default)]
pub(crate) struct Level(pub(super) f64);

impl Controller {
    pub fn advance(&mut self, parameters: &Parameters, rates: ControllerRates, lfo: f32) -> Level {
        let target = f64::from(parameters[VCA_LEVEL]);
        let level = self.level.get_or_insert(target);
        *level += rates.level_change * (target - *level);
        if (*level - target).abs() < 1e-12 {
            *level = target;
        }
        let bias = lookup(&LEVEL_AMPS, *level * 512.);
        let inverting = -5. * f64::from(lfo) * 120. / 390.;
        self.lfo_volts += rates.lfo_change * (inverting - self.lfo_volts);
        self.lfo_volts = self.lfo_volts.max(-0.6); // D15
        let modulation = self.lfo_volts * LFO_DIVIDERS[parameters[VCA_LFO_MODULATION] as usize];
        let differential = (REFERENCE_VOLTS - modulation) / THERMAL_PAIR_VOLTS;
        let lm39_volts = 100e3 * bias * pair_current(differential);
        Level(pair_current(
            lm39_volts * 470. / (100470. * THERMAL_PAIR_VOLTS),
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
