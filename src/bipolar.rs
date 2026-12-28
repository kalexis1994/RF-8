//! Normalized bipolar OTA current shared by the BA662 and IR3109.
pub(crate) const THERMAL_PAIR_VOLTS: f64 = 2. * 8.617_333_262e-5 * 298.15;
// Odd [7/6] Padé approximation near the origin. Use the exact tails
// to avoid an artificial current plateau with a nonzero derivative.
#[inline(always)]
pub(crate) fn pair_current(normalized: f64) -> f64 {
    if normalized.abs() > 3. {
        return normalized.tanh();
    }
    let x = normalized;
    let square = x * x;
    x * (135135. + square * (17325. + square * (378. + square)))
        / (135135. + square * (62370. + square * (3150. + 28. * square)))
}
