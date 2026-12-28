//! JP-8 service notes p. 12, module board. Values are in ohms, farads,
//! seconds and volts. Alternating pole signs are absorbed into the states.
use std::f64::consts::PI;

pub(super) const TP4_PEAK_VOLTS: f64 = 5.;
const THERMAL_PAIR_VOLTS: f64 = 2. * 8.617_333_262e-5 * 298.15;
const STAGE_FEEDBACK: f64 = 68e3;
const STAGE_GROUND: f64 = 560.;
const SOURCE_RESISTANCE: f64 = 150e3;
pub(super) const SOURCE_GAIN: f64 = STAGE_FEEDBACK / SOURCE_RESISTANCE;
const FIRST_DIVISOR: f64 = 1. + SOURCE_GAIN + STAGE_FEEDBACK / STAGE_GROUND;
const OTHER_DIVISOR: f64 = 2. + STAGE_FEEDBACK / STAGE_GROUND;
pub(super) const FIRST_RATE_RATIO: f64 = OTHER_DIVISOR / FIRST_DIVISOR;
pub(super) const FIRST_SCALE: f64 = THERMAL_PAIR_VOLTS * FIRST_DIVISOR;
pub(super) const OTHER_SCALE: f64 = THERMAL_PAIR_VOLTS * OTHER_DIVISOR;
pub(super) const POLE_FARADS: f64 = 240e-12;

// IC26A, R141A/R142A and C45A.
pub(super) const HIGH_PASS_DIVISOR: f64 = (150e3 + 470.) / 470.;
pub(super) const HIGH_PASS_SCALE: f64 = THERMAL_PAIR_VOLTS * HIGH_PASS_DIVISOR;
pub(super) const HIGH_PASS_FARADS: f64 = 680e-12;

// IC25A. Both inputs have 100 kΩ / 1.5 kΩ dividers. The positive input
// also sees R137A and the parallel load of R138A and R136A + R134A.
const RETURN_RESISTANCE: f64 = 100e3 + 1.5e3;
const FEED_LOAD: f64 = 10e3 * RETURN_RESISTANCE / (10e3 + RETURN_RESISTANCE);
pub(super) const FEED_GAIN: f64 = FEED_LOAD / (150e3 + FEED_LOAD);
pub(super) const RETURN_DIVISOR: f64 = RETURN_RESISTANCE / 1.5e3;
pub(super) const RESONANCE_SCALE: f64 = THERMAL_PAIR_VOLTS * RETURN_RESISTANCE / 1.5e3;

#[derive(Clone, Copy)]
pub(crate) struct Circuit {
    pub seconds: f64,
    pub(super) feed: Coupling,
    pub(super) feedback: Coupling,
    pub(super) output: Coupling,
}

impl Circuit {
    pub fn new(seconds: f64) -> Self {
        Self {
            seconds,
            feed: Coupling::new(seconds, 150e3 + FEED_LOAD, 0.1e-6),
            feedback: Coupling::new(seconds, RETURN_RESISTANCE, 0.47e-6),
            output: Coupling::new(seconds, 100e3 + 470., 1e-6),
        }
    }

    pub fn prewarp(self, hz: f64) -> f64 {
        (PI * (hz * self.seconds).min(0.18)).tan()
    }
}

#[derive(Clone, Copy)]
pub(super) struct Coupling {
    pub direct: f64,
}

impl Coupling {
    fn new(seconds: f64, resistance: f64, capacitance: f64) -> Self {
        Self {
            direct: (1. + seconds / (2. * resistance * capacitance)).recip(),
        }
    }

    pub fn highpass(self, memory: &mut f64, volts: f64) -> f64 {
        let difference = volts - *memory;
        *memory += 2. * (1. - self.direct) * difference;
        difference * self.direct
    }
}
