//! Feedback networks in IC5A and IC13A. The input is the mean junction
//! voltage over this interval. Evaluate both the endpoint and the integral.
use super::{
    PitchPath,
    integrator::{Sweep, Tap},
};

use crate::rc_feedback::RcFeedback;

#[derive(Default, Clone, Copy)]
pub struct SineStage {
    feedback_volts: f64,
}

impl SineStage {
    pub fn synchronized_output(
        &mut self,
        slave: Sweep,
        master: Sweep,
        mean: f64,
        path: &PitchPath,
    ) -> f64 {
        // IC13A keeps its charge across the TR8A reset. Integrate the
        // two sides in order. Multi-reset ultrasonic cases stay bounded.
        let edge = (1. - master.start) / master.cycles;
        if !(1e-9..1. - 1e-9).contains(&edge) || master.start + master.cycles >= 2. {
            return self.output(mean, path.sine_feedback);
        }
        let mut section = |start, fraction| {
            let interval = Sweep {
                start,
                cycles: slave.cycles * fraction,
                ..slave
            };
            let feedback = RcFeedback::new(path.substep_seconds * fraction, 100e3, 100e-12);
            fraction * self.output(interval.mean(Tap::SineJunction), feedback)
        };
        section(slave.start, edge) + section(slave.reset_phase(slave.cycles * edge), 1. - edge)
    }

    pub fn output(&mut self, junction: f64, coefficients: RcFeedback) -> f64 {
        junction + 10. * coefficients.advance(&mut self.feedback_volts, junction)
    }
}

#[derive(Default, Clone, Copy)]
pub struct TriangleStage {
    centered_fold_volts: f64,
}

impl TriangleStage {
    pub fn output(&mut self, ideal: f64, coefficients: RcFeedback) -> f64 {
        // IC5A sees a 5..10 V fold. Its gain is one at high frequency
        // and two at DC. Store the AC component around the 7.5 V bias.
        let centered_fold = (ideal - 5.) * 0.5;
        5. + centered_fold + coefficients.advance(&mut self.centered_fold_volts, centered_fold)
    }
}
