//! IC24, R130 and C43. Solve a held OTA current up to the first rail hit.
use super::FEEDBACK_OHMS;
use crate::rc_feedback::RcFeedback;

const TIME_CONSTANT: f64 = FEEDBACK_OHMS * 10e-12;
pub(super) const SWING: f64 = 13.5;
const MAX_SLOPE: f64 = 13e6; // TL082-N typical, V/s at ±15 V
const LINEAR_ERROR: f64 = MAX_SLOPE * TIME_CONSTANT;

pub(super) struct OutputStage {
    seconds: f64,
    linear: RcFeedback,
}

impl OutputStage {
    pub fn new(seconds: f64) -> Self {
        Self {
            seconds,
            linear: RcFeedback::new(seconds, FEEDBACK_OHMS, 10e-12),
        }
    }

    pub fn advance(&self, state: &mut f64, target: f64) -> f64 {
        if target.abs() <= SWING && (target - *state).abs() <= LINEAR_ERROR {
            return self.linear.advance(state, target);
        }
        self.large_signal(state, target)
    }

    fn large_signal(&self, state: &mut f64, target: f64) -> f64 {
        // Reflect falling edges so the active rail is always positive.
        let sign = (target - *state).signum();
        let target = sign * target;
        let initial = sign * *state;
        let knee = (target - LINEAR_ERROR).clamp(initial, SWING);
        let slew = ((knee - initial) / MAX_SLOPE).min(self.seconds);
        let mut area = slew * (initial + 0.5 * MAX_SLOPE * slew);
        let remaining = self.seconds - slew;
        if remaining == 0. {
            *state = sign * (initial + MAX_SLOPE * slew).min(SWING);
            return sign * area / self.seconds;
        }

        let error = target - knee;
        let end = target - error * (-remaining / TIME_CONSTANT).exp();
        let final_voltage = if end > SWING {
            let crossing = (TIME_CONSTANT * (error / (target - SWING)).ln()).clamp(0., remaining);
            area +=
                target * crossing - TIME_CONSTANT * (SWING - knee) + SWING * (remaining - crossing);
            SWING
        } else {
            area += target * remaining - TIME_CONSTANT * (end - knee);
            end
        };
        *state = sign * final_voltage;
        sign * area / self.seconds
    }
}
