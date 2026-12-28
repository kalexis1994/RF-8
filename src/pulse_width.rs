//! Shared by the factory translator and both oscillator comparators.
// Service section 11. C2 is nine semitones below the 442 Hz reference.
pub const MINIMUM_DUTY: f64 = 30e-6 * 442. * 0.594_603_557_501_360_5;
/// Manual PWM travel from a square to the minimum service duty, in cycles.
pub const PWM_SPAN: f64 = 0.5 - MINIMUM_DUTY;
