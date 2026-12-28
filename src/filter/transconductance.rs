//! Bipolar differential-pair reduction. The current limit is referred
//! back to the driving voltage so all solver states stay in volts.

#[derive(Clone, Copy)]
pub(super) struct Tangent {
    pub slope: f64,
    pub intercept: f64,
}

// Odd [7/6] Padé approximation. Limit the argument before evaluating
// the polynomial so a large transient cannot reverse the slope.
fn pair_current(normalized: f64) -> f64 {
    let x = normalized.clamp(-4.5, 4.5);
    let square = x * x;
    x * (135135. + square * (17325. + square * (378. + square)))
        / (135135. + square * (62370. + square * (3150. + 28. * square)))
}

pub(super) fn tangent(volts: f64, scale: f64) -> Tangent {
    let current = pair_current(volts / scale);
    let slope = 1. - current * current;
    Tangent {
        slope,
        intercept: scale * current - slope * volts,
    }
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
