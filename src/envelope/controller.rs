//! Panel D loading and the two held sustain voltages on each controller.
use super::{EnvelopeTiming, PEAK_VOLTS};
use crate::parameters::*;

#[derive(Clone, Copy)]
pub(crate) struct Shape {
    pub attack_fraction: f64,
    pub decay_exponent: f64,
    pub sustain_volts: f64,
    pub release_exponent: f64,
    pub minimum_time_release_exponent: f64,
    pub key_follow: bool,
    pub polarity: f64,
}

pub(crate) struct ControllerRates {
    targets: [Shape; 2],
    sustain_step: f64,
}

impl ControllerRates {
    pub fn new(parameters: &Parameters, sample_rate_hz: f32, timing: &[EnvelopeTiming; 2]) -> Self {
        let seconds = 1. / f64::from(sample_rate_hz);
        let shape = |profile: &EnvelopeTiming,
                     [attack, decay, sustain, release, tracking]: [usize; 5]| {
            let [rise, fall, tail] =
                profile.durations([parameters[attack], parameters[decay], parameters[release]]);
            // Tail times denote 1% remaining error, including nonzero sustain.
            Shape {
                attack_fraction: seconds / rise,
                decay_exponent: seconds * 100f64.ln() / fall,
                sustain_volts: PEAK_VOLTS * f64::from(parameters[sustain]),
                release_exponent: seconds * 100f64.ln() / tail,
                minimum_time_release_exponent: seconds * 100f64.ln()
                    / profile.durations([0.; 3])[2],
                key_follow: parameters[tracking] > 0.5,
                polarity: 1.,
            }
        };
        let mut first = shape(
            &timing[0],
            [
                ENVELOPE_ONE_ATTACK,
                ENVELOPE_ONE_DECAY,
                ENVELOPE_ONE_SUSTAIN,
                ENVELOPE_ONE_RELEASE,
                ENVELOPE_ONE_KEY_FOLLOW,
            ],
        );
        first.polarity = if parameters[ENVELOPE_ONE_POLARITY] > 0.5 {
            -1.
        } else {
            1.
        };
        let second = shape(
            &timing[1],
            [
                ENVELOPE_TWO_ATTACK,
                ENVELOPE_TWO_DECAY,
                ENVELOPE_TWO_SUSTAIN,
                ENVELOPE_TWO_RELEASE,
                ENVELOPE_TWO_KEY_FOLLOW,
            ],
        );
        Self {
            targets: [first, second],
            sustain_step: -(-seconds / (1000. * 10e-6)).exp_m1(),
        }
    }
}

#[derive(Default)]
pub(crate) struct Controller {
    sustain_volts: Option<[f64; 2]>,
}

impl Controller {
    pub fn advance(&mut self, rates: &ControllerRates) -> [Shape; 2] {
        let mut shapes = rates.targets;
        let voltages = self
            .sustain_volts
            .get_or_insert_with(|| shapes.map(|shape| shape.sustain_volts));
        for (voltage, shape) in voltages.iter_mut().zip(&mut shapes) {
            *voltage += (shape.sustain_volts - *voltage) * rates.sustain_step;
            shape.sustain_volts = *voltage;
        }
        shapes
    }
}
