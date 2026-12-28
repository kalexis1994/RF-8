//! Shared by the factory translator and both oscillator comparators.
// Roland §§6 and 11. The C2 key is nine semitones below A2.
// The service drawing sets VCO-1 to 2 feet, two octaves above 8 feet.
const C2_AT_EIGHT_FEET_HZ: f64 = 442. * 0.594_603_557_501_360_5;
pub const MINIMUM_DUTY: f64 = 30e-6 * (4. * C2_AT_EIGHT_FEET_HZ);
/// Manual PWM travel from a square to the minimum service duty, in cycles.
pub const PWM_SPAN: f64 = 0.5 - MINIMUM_DUTY;
