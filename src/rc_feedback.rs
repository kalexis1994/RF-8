//! Exact endpoint and interval mean for a held input to a first-order RC.
#[derive(Clone, Copy)]
pub(crate) struct RcFeedback {
    change: f64,
    retained_mean: f64,
}

impl RcFeedback {
    pub fn new(seconds: f64, resistance_ohms: f64, capacitance_farads: f64) -> Self {
        let time_constants = seconds / (resistance_ohms * capacitance_farads);
        let change = -(-time_constants).exp_m1();
        Self {
            change,
            retained_mean: change / time_constants,
        }
    }

    pub fn advance(self, state: &mut f64, input: f64) -> f64 {
        let difference = input - *state;
        *state += difference * self.change;
        input - difference * self.retained_mean
    }
}
