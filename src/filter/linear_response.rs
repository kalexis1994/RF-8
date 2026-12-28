//! Independent continuous small-signal transfer shared by tests and the VCF bench.
use std::f64::consts::TAU;

#[derive(Clone, Copy)]
pub(super) struct Phasor(pub(super) f64, pub(super) f64);

impl Phasor {
    pub(super) fn multiply(self, rhs: Self) -> Self {
        Self(
            self.0 * rhs.0 - self.1 * rhs.1,
            self.0 * rhs.1 + self.1 * rhs.0,
        )
    }
    pub(super) fn inverse(self) -> Self {
        let squared = self.0 * self.0 + self.1 * self.1;
        Self(self.0 / squared, -self.1 / squared)
    }
    fn add_scaled_to_unity(self, factor: f64) -> Self {
        Self(1. + factor * self.0, factor * self.1)
    }
    pub(super) fn db(self) -> f64 {
        20. * self.0.hypot(self.1).log10()
    }
}

pub(super) fn analog_response(
    hz: f64,
    pole_hz: f64,
    highpass: f64,
    feedback: f64,
    steep: bool,
) -> Phasor {
    let low = |pole| Phasor(1., hz / pole).inverse();
    let high = |pole: f64| Phasor(1., -pole / hz).inverse();
    let first = pole_hz * (2. + 68000. / 560.) / (1. + 68000. / 560. + 68000. / 150000.);
    let second = low(first).multiply(low(pole_hz));
    let fourth = second.multiply(low(pole_hz)).multiply(low(pole_hz));
    let load = 1. / (1. / 10000. + 1. / 101500.);
    let compensation = high(1. / (TAU * 1e-7 * (150000. + load)))
        .add_scaled_to_unity(feedback * load / (150000. + load) * 150. / 68.);
    let denominator = fourth
        .multiply(high(1. / (TAU * 0.47e-6 * 101500.)))
        .add_scaled_to_unity(feedback);
    let tap = if steep { fourth } else { second };
    high(highpass)
        .multiply(compensation)
        .multiply(tap)
        .multiply(denominator.inverse())
        .multiply(high(1. / (TAU * 1e-6 * 100470.)))
}
