//! Estimate a common filter trajectory from two registers.
use super::{linear_response::analog_response, spectrum::*};

// Use the engine's nominal key-rate law, including its keyboard pivot.
const PEAK_VOLTS: f64 = 10.;
#[allow(dead_code)]
#[path = "../../src/envelope/calibration.rs"]
mod calibration;

#[derive(Debug, Clone, Copy)]
pub struct Sweep {
    pub steep: bool,
    pub follow: bool,
    pub pole_hz: f64,
    pub span_octaves: f64,
    pub decay_seconds: f64,
    pub feedback: f64,
    pub tracking: f64,
}

impl Sweep {
    fn rate(self, key: u8) -> f64 {
        if self.follow {
            calibration::EnvelopeCalibration::default().key_rate(key)
        } else {
            1.
        }
    }
    pub fn panel_decay(self) -> f64 {
        self.decay_seconds * self.rate(60) * 100_f64.ln()
    }
    pub fn pole(self, note: Note, time: f64) -> f64 {
        let decay = (-time * self.rate(note.key) / (self.decay_seconds * self.rate(60))).exp();
        self.pole_hz * (self.tracking * note.octaves() + self.span_octaves * decay).exp2()
    }

    pub fn response(self, signal: &Spectrum) -> Vec<f64> {
        let mut levels = Vec::with_capacity(signal.levels.len());
        for (frame, pitch) in signal.pitches.iter().enumerate() {
            let pole = self.pole(signal.note, seconds(frame));
            for harmonic in 1..=signal.note.partials {
                levels.push(
                    analog_response(pitch * harmonic as f64, pole, 0., self.feedback, self.steep)
                        .db(),
                );
            }
        }
        levels
    }

    pub fn residual(self, signal: &Spectrum) -> f64 {
        let mut error = self.response(signal);
        for (value, measured) in error.iter_mut().zip(&signal.levels) {
            *value -= measured;
        }
        center(&mut error, signal.note.partials);
        rms(&error)
    }

    pub fn score(self, training: [&Spectrum; 2]) -> f64 {
        rms(&training.map(|note| self.residual(note)))
    }
}

pub fn estimate(training: [&Spectrum; 2], steep: bool, follow: bool) -> Sweep {
    // Bounded coordinate search. Compare both taps using the same starts.
    let candidate = |[pole_hz, span_octaves, decay_seconds, feedback, tracking]: [f64; 5]| Sweep {
        steep,
        follow,
        pole_hz,
        span_octaves,
        decay_seconds,
        feedback,
        tracking,
    };
    let bounds = [400.0..=5000., 0.01..=5., 0.05..=2.1, 0.0..=3.83, 0.0..=1.2];
    let mut best = (f64::INFINITY, [0.; 5]);
    for start in [
        [1600., 1.5, 1.1, 1.55, 0.8],
        [2300., 2., 0.6, 0.65, 0.4],
        [1100., 1., 1.6, 2.5, 1.],
    ] {
        let mut values = start;
        let mut steps = [160., 0.2, 0.15, 0.25, 0.1];
        let mut error = candidate(values).score(training);
        for _ in 0..100 {
            let previous = error;
            for index in 0..steps.len() {
                for direction in [-1., 1.] {
                    let mut trial = values;
                    trial[index] += direction * steps[index];
                    if !bounds[index].contains(&trial[index]) {
                        continue;
                    }
                    let score = candidate(trial).score(training);
                    if score < error {
                        error = score;
                        values = trial;
                    }
                }
            }
            if previous == error {
                steps = steps.map(|v| v * 0.5);
            }
            if steps[0] < 0.01 {
                break;
            }
        }
        if error < best.0 {
            best = (error, values);
        }
    }
    candidate(best.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_sweep_recovers_feedback_and_register_scaling() {
        let target = Sweep {
            steep: true,
            follow: true,
            pole_hz: 1500.,
            span_octaves: 1.3,
            decay_seconds: 0.9,
            feedback: 1.7,
            tracking: 0.75,
        };
        let examples = [LOW, HIGH].map(|note| {
            let mut data = Spectrum {
                note,
                pitches: vec![260. * note.octaves().exp2(); FRAMES],
                levels: vec![],
            };
            data.levels = target.response(&data);
            for (i, v) in data.levels.iter_mut().enumerate() {
                *v -= 0.3 * (i / note.partials) as f64
                    + 20. * ((i % note.partials + 1) as f64).log10();
            }
            data
        });
        let result = estimate(examples.each_ref(), true, true);
        assert!((target.pole_hz - result.pole_hz).abs() < 20.);
        assert!((target.tracking - result.tracking).abs() < 0.02);
        assert!((target.feedback - result.feedback).abs() < 0.03);
        assert!(result.score(examples.each_ref()) < 0.03);
    }
}
