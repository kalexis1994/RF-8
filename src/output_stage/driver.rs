//! First-order feedback with a causal quadratic fit to the incoming signal.
//! All exponential coefficients are prepared outside the substep loop.
pub(super) struct Pole {
    change: f64,
    ramp: f64,
    curvature: f64,
}

impl Pole {
    pub fn new(seconds: f64, tau: f64) -> Self {
        let span = seconds / tau;
        let change = -(-span).exp_m1();
        let ramp = 1. - change / span;
        // Integrate s(s-1)/2 against the RC impulse response on [0,1].
        // Avoid cancellation for long time constants on the balanced pair.
        let curvature = if span < 0.001 {
            span * (-1. / 12. + span * (1. / 24. - span / 80.))
        } else {
            (0.5 * change - ramp) / span
        };
        Self {
            change,
            ramp,
            curvature,
        }
    }
}

#[derive(Default)]
pub(super) struct Response {
    previous: f64,
    previous_difference: f64,
    voltage: f64,
}

impl Response {
    fn increment(&mut self, target: f64, pole: &Pole) -> f64 {
        let difference = target - self.previous;
        let delta = pole.change * (self.previous - self.voltage)
            + pole.ramp * difference
            + pole.curvature * (difference - self.previous_difference);
        self.previous_difference = difference;
        self.previous = target;
        delta
    }

    pub fn drive(&mut self, target: f64, pole: &Pole, step: f64, swing: f64) -> f64 {
        let delta = self.increment(target, pole);
        self.voltage = (self.voltage + delta.clamp(-step, step)).clamp(-swing, swing);
        self.voltage
    }

    pub fn coupled(&mut self, differential: f64, pole: &Pole) -> f64 {
        let delta = self.increment(differential, pole);
        self.voltage += delta;
        differential - self.voltage
    }
}

#[derive(Default)]
pub(super) struct Summer {
    volts: f64,
}

impl Summer {
    pub fn advance(&mut self, target: f64, step: f64) -> f64 {
        // IC1's linear pole is already included in each IC29 contribution.
        let change = (target - self.volts).clamp(-step, step);
        self.volts = (self.volts + change).clamp(-13., 13.);
        self.volts
    }
}
