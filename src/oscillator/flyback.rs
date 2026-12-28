//! Phase zero is the upper comparator edge. During flyback the same
//! capacitor traverses the selector transfer functions in reverse.
use super::integrator::PhaseIntegral;

#[derive(Clone, Copy, Default)]
pub(super) struct Flyback {
    fraction: f64,
}

impl Flyback {
    /// Approximate the high-frequency linearity trim by the first term
    /// of 1 / (1 - f * t). Keep the rising interval nonzero in extreme FM.
    pub fn period(nominal_hz: f64, seconds: f64) -> (Self, f64) {
        let load = nominal_hz * seconds;
        let charging_hz = nominal_hz * (1. + load);
        let actual_hz = charging_hz / (1. + charging_hz * seconds);
        (
            Self {
                fraction: actual_hz * seconds,
            },
            actual_hz,
        )
    }

    pub fn phase(self, charge: f64, returning: bool) -> f64 {
        if returning {
            self.fraction * (1. - charge)
        } else {
            self.fraction + (1. - self.fraction) * charge
        }
    }

    pub fn charge(self, phase: f64) -> (f64, bool) {
        if phase < self.fraction {
            (1. - phase / self.fraction, true)
        } else {
            ((phase - self.fraction) / (1. - self.fraction), false)
        }
    }

    pub fn is_instant(self) -> bool {
        self.fraction == 0.
    }

    pub fn rising_span(self, start: f64, cycles: f64) -> Option<f64> {
        (start >= self.fraction && start + cycles <= 1.).then(|| cycles / (1. - self.fraction))
    }

    fn primitive(self, tap: impl PhaseIntegral, phase: f64) -> f64 {
        if self.is_instant() {
            return tap.integral(phase);
        }
        let (charge, returning) = self.charge(phase);
        let traversed = if returning {
            -self.fraction
        } else {
            1. - self.fraction
        };
        self.fraction * tap.integral(1.) + traversed * tap.integral(charge)
    }

    pub fn area(self, tap: impl PhaseIntegral, start: f64, cycles: f64) -> f64 {
        let end = start + cycles;
        end.floor() * tap.integral(1.) + self.primitive(tap, end.fract())
            - self.primitive(tap, start)
    }
}
