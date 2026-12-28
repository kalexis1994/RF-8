//! IC29 large-signal trajectory, including R166 and the IC1 virtual ground.
//! Use the µPC4558 family as a proxy for the TL4558 designation on sheet 12.
use super::{BUS_SECONDS, Output, OutputRates, SUMMING_GAIN, VOICE_SECONDS};

const DIVIDER: f64 = 68. / 70.2;
const LIMIT: f64 = 14. * DIVIDER;
const SLOPE: f64 = 1e6 * DIVIDER;
const KNEE: f64 = SLOPE * VOICE_SECONDS;

pub(super) fn limited(start: f64, target: f64) -> bool {
    target.abs() > LIMIT || (target - start).abs() > KNEE
}

impl Output {
    pub(super) fn advance_limited(&mut self, target: f64, seconds: f64) {
        // A held current gives at most three sections: slew, RC, rail.
        let sign = (target - self.tp6_volts).signum();
        let speed = sign * SLOPE;
        let distance = ((target - self.tp6_volts).abs() - KNEE)
            .max(0.)
            .min((LIMIT - sign * self.tp6_volts).max(0.));
        let slew = (distance / SLOPE).min(seconds);
        if slew > 0. {
            self.follow_ramp(speed, slew);
        }
        let remaining = seconds - slew;
        if remaining <= 0. {
            return;
        }
        if target.abs() <= LIMIT {
            self.advance_linear(target, OutputRates::new(remaining));
            return;
        }
        let rail = sign * LIMIT;
        let crossing = VOICE_SECONDS * ((target - self.tp6_volts) / (target - rail)).ln();
        let decay = crossing.clamp(0., remaining);
        if decay > 0. {
            self.advance_linear(target, OutputRates::new(decay));
        }
        if decay < remaining {
            self.tp6_volts = rail;
            self.follow_ramp(0., remaining - decay);
        }
    }

    // Integrate IC1 against the actual rising or falling input, avoiding
    // a fictitious held peak or a second feedback pole on the shared bus.
    fn follow_ramp(&mut self, speed: f64, seconds: f64) {
        let change = -(-seconds / BUS_SECONDS).exp_m1();
        let drive = change * self.tp6_volts + speed * (seconds - BUS_SECONDS * change);
        self.bus_volts += -change * self.bus_volts - SUMMING_GAIN * drive;
        self.tp6_volts = (self.tp6_volts + speed * seconds).clamp(-LIMIT, LIMIT);
    }
}
