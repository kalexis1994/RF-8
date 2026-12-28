//! Bipolar differential-pair reduction. The current limit is referred
//! back to the driving voltage so all solver states stay in volts.

use crate::bipolar::pair_current;

#[derive(Clone, Copy)]
pub(super) struct Tangent {
    pub slope: f64,
    pub intercept: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct DifferentialPair {
    pub scale: f64,
    pub imbalance: f64,
}

impl DifferentialPair {
    // Subtract the quiescent current and preserve the measured small-signal gm.
    // tanh(x + b) reduces to this form with imbalance = tanh(b).
    #[inline(always)]
    pub fn linearize(self, volts: f64) -> Tangent {
        let current = pair_current(volts / self.scale);
        // Matched stages need no bias correction or extra division.
        if self.imbalance == 0. {
            let slope = 1. - current * current;
            return Tangent {
                slope,
                intercept: self.scale * current - slope * volts,
            };
        }
        let correction = (1. + self.imbalance * current).recip();
        let slope = (1. - current * current) * correction * correction;
        Tangent {
            slope,
            intercept: self.scale * current * correction - slope * volts,
        }
    }
}

pub(super) fn tangent(volts: f64, scale: f64) -> Tangent {
    DifferentialPair {
        scale,
        imbalance: 0.,
    }
    .linearize(volts)
}

pub(super) fn highpass(memory: &mut f64, input: f64, step: f64, offset: f64) -> f64 {
    if step == 0. {
        *memory = 0.;
        return input;
    }
    let difference = input - *memory + offset;
    let estimate = difference / (1. + step);
    let pair = tangent(estimate, super::network::HIGH_PASS_SCALE);
    let output = (difference - step * pair.intercept) / (1. + step * pair.slope);
    *memory += 2. * (difference - output);
    output - offset
}
