//! IR3R01 timing capacitor in output-referred volts. See docs/envelopes.
mod calibration;
mod controller;
mod timing;
pub use timing::EnvelopeTiming;
pub(crate) use timing::loaded_wiper;
#[cfg(test)]
mod articulation_tests;
#[cfg(test)]
mod measurements;
#[cfg(test)]
mod processor_tests;
pub use calibration::EnvelopeCalibration;
pub(crate) use controller::{Controller, ControllerRates, Shape};

const PEAK_VOLTS: f64 = 10.;

#[derive(Default, Clone, Copy, PartialEq, Debug)]
enum Phase {
    #[default]
    Idle,
    Attack,
    SustainTracking,
    Release,
}

#[derive(Default, Clone, Copy)]
pub(crate) struct Envelope {
    pub calibration: EnvelopeCalibration,
    volts: f64,
    phase: Phase,
    key: u8,
    key_rate: f64,
    cached_exponent: f64,
    cached_step: f64,
}

impl Envelope {
    pub fn install(&mut self, calibration: EnvelopeCalibration) {
        self.calibration = calibration;
        self.key_rate = calibration.key_rate(self.key);
    }

    pub fn track_key(&mut self, key: u8) {
        self.key = key;
        self.key_rate = self.calibration.key_rate(key);
    }

    // The coupling capacitor feeds a gate edge to pin 14. A KCV change
    // under a continuous gate can change the rate without restarting attack.
    pub fn trigger(&mut self, key: u8) {
        self.track_key(key);
        self.phase = Phase::Attack;
    }

    fn step(&mut self, exponent: f64) -> f64 {
        if exponent != self.cached_exponent {
            self.cached_exponent = exponent;
            self.cached_step = -(-exponent).exp_m1();
        }
        self.cached_step
    }

    fn attack(&mut self, shape: Shape, speed: f64) {
        let rail = self.calibration.charging_rail_volts;
        let exponent = self.calibration.attack_span * shape.attack_fraction * speed;
        let before = self.volts;
        self.volts += (rail - before) * self.step(exponent);
        if self.volts >= PEAK_VOLTS {
            // Solve the comparator crossing inside this sample, including
            // retriggers where the remaining distance can be arbitrarily small.
            let crossing = ((PEAK_VOLTS - before) / (rail - PEAK_VOLTS)).ln_1p() / exponent;
            let remaining = (1. - crossing).clamp(0., 1.);
            self.phase = Phase::SustainTracking;
            self.volts = PEAK_VOLTS
                + (shape.sustain_volts - PEAK_VOLTS)
                    * self.step(shape.decay_exponent * speed * remaining);
        }
    }

    pub fn advance(&mut self, gate: bool, shape: Shape) -> f32 {
        if !gate && self.phase != Phase::Idle {
            self.phase = Phase::Release;
        }
        let speed = self.calibration.speed * if shape.key_follow { self.key_rate } else { 1. };
        match self.phase {
            Phase::Attack => self.attack(shape, speed),
            Phase::SustainTracking => {
                self.volts +=
                    (shape.sustain_volts - self.volts) * self.step(shape.decay_exponent * speed);
            }
            Phase::Release => {
                self.volts -= self.volts * self.step(shape.release_exponent * speed);
                if self.volts < 1e-10 {
                    self.volts = 0.;
                    self.phase = Phase::Idle;
                }
            }
            Phase::Idle => return 0.,
        }
        (shape.polarity * self.volts / PEAK_VOLTS) as f32
    }
}
