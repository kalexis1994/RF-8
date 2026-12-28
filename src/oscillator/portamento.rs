//! OPH122A IC29, after the KCV holds and before the pitch summer.
//! The differential pair sees 560 Ω / (56 kΩ + 560 Ω) of the error.
use crate::parameters::*;

const ERROR_SCALE_VOLTS: f64 = 2. * 0.0257 * (56_000. + 560.) / 560.;

#[derive(Clone, Copy)]
pub(super) struct Rate {
    retention: f64,
}

impl Rate {
    pub fn new(panel: &Parameters, sample_rate_hz: f32) -> Self {
        let travel = f64::from(panel[PORTAMENTO_TIME]);
        // Effective small-signal time constants. Endpoints are estimates.
        let tau = 0.002 * 500_f64.powf(travel);
        let retention = if panel[PORTAMENTO_MODE] == 0. || travel == 0. {
            0.
        } else {
            (-1. / (tau * f64::from(sample_rate_hz))).exp()
        };
        Self { retention }
    }
}

#[derive(Default, Clone, Copy)]
pub(super) struct Glide {
    volts: Option<[f64; 2]>,
}

impl Glide {
    pub fn advance(&mut self, target: [f64; 2], rate: Rate) -> [f64; 2] {
        let memory = self.volts.get_or_insert(target);
        for (value, goal) in memory.iter_mut().zip(target) {
            let error = goal - *value;
            // Exact held-input step for dV/dt = scale/tau * tanh(error/scale).
            *value = if rate.retention == 0. || error.abs() < 1e-11 {
                goal
            } else {
                goal - ERROR_SCALE_VOLTS
                    * ((error / ERROR_SCALE_VOLTS).sinh() * rate.retention).asinh()
            };
        }
        *memory
    }
}

#[cfg(test)]
mod assignment_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_cores_slide_from_their_own_last_voltage_independent_of_rate() {
        let mut p = PANEL_DEFAULTS;
        p[PORTAMENTO_MODE] = 1.;
        p[PORTAMENTO_TIME] = 1.;
        let run = |hz: usize| {
            let rate = Rate::new(&p, hz as f32);
            let mut glide = Glide::default();
            assert_eq!(glide.advance([2., 7.], rate), [2., 7.]);
            let mut result = [0.; 2];
            for _ in 0..hz / 4 {
                result = glide.advance([4., 5.], rate);
            }
            assert!((2.3..2.5).contains(&result[0]));
            assert!((result[0] + result[1] - 9.).abs() < 1e-10);
            assert_eq!(
                glide.advance([4., 5.], Rate::new(&PANEL_DEFAULTS, hz as f32)),
                [4., 5.]
            );
            result[0]
        };
        assert!((run(44100) - run(96000)).abs() < 1e-10);
    }
}
