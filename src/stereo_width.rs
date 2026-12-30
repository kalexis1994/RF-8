//! Optional stereo monitoring for the Mix jack, downstream of the hardware model.
//! A band-limited difference signal moves between two short delays. The dry Mix
//! sample remains the mid channel at every width, including during automation.
mod echo;
use crate::parameters::*;
use echo::StereoEcho;
use std::f32::consts::TAU;

pub(crate) struct StereoWidth {
    echo: StereoEcho,
    history: Box<[f32]>,
    cursor: usize,
    valid: usize,
    rate: f32,
    phase: f64,
    width: f32,
    low: f32,
    band: f32,
    bass_step: f32,
    treble_step: f32,
    width_step: f32,
}

impl StereoWidth {
    pub fn new(rate: f32) -> Self {
        let step = |hz: f32| 1. - (-TAU * hz / rate).exp();
        Self {
            echo: StereoEcho::new(rate),
            history: vec![0.; (0.026 * rate).ceil() as usize + 2].into_boxed_slice(),
            cursor: 0,
            valid: 0,
            rate,
            phase: 0.,
            width: 0.,
            low: 0.,
            band: 0.,
            bass_step: step(170.),
            treble_step: step(6200.),
            width_step: step(35.),
        }
    }

    // Invalidate the ring in constant time, including on All Sound Off.
    pub fn reset(&mut self) {
        self.echo.reset();
        self.cursor = 0;
        self.valid = 0;
        self.phase = 0.;
        self.width = 0.;
        self.low = 0.;
        self.band = 0.;
    }

    fn delayed(&self, seconds: f32) -> f32 {
        let samples = seconds * self.rate;
        let whole = samples as usize;
        let read = |age| {
            if age > self.valid {
                return 0.;
            }
            let index = if self.cursor >= age {
                self.cursor - age
            } else {
                self.history.len() + self.cursor - age
            };
            self.history[index]
        };
        let first = read(whole);
        first + (samples - whole as f32) * (read(whole + 1) - first)
    }

    pub fn route(&mut self, dry: [f32; 2], settings: &Parameters, tuning: bool) -> [f32; 2] {
        if tuning || settings[OUTPUT_JACK] != 0. || settings[OUTPUT_LEVEL] == 0. {
            if self.valid != 0 {
                self.reset();
            }
            return dry;
        }
        self.process(dry[0], settings[STEREO_WIDTH], settings[STEREO_ECHO])
    }

    fn process(&mut self, mid: f32, target: f32, echo: f32) -> [f32; 2] {
        if target == 0. && self.width < 1e-5 {
            if self.valid != 0 {
                self.reset();
            }
            return [mid; 2];
        }
        self.width += (target - self.width) * self.width_step;

        // Keep bass near center and avoid exaggerated high-frequency edges.
        self.low += self.bass_step * (mid - self.low);
        self.band += self.treble_step * (mid - self.low - self.band);
        let triangle = 1. - 4. * (self.phase as f32 - 0.5).abs();
        let sweep = triangle * (1.5 - 0.5 * triangle * triangle);
        self.phase += 0.37 / f64::from(self.rate);
        if self.phase >= 1. {
            self.phase -= 1.;
        }
        let difference =
            self.delayed(0.013 + 0.0023 * sweep) - self.delayed(0.022 - 0.0017 * sweep);
        self.history[self.cursor] = self.band;
        self.cursor += 1;
        if self.cursor == self.history.len() {
            self.cursor = 0;
        }
        self.valid = (self.valid + 1).min(self.history.len());

        // Limit only the side component, preserving both the center and polarity.
        let available = 1. - mid.abs();
        let short_side = 0.54 * self.width * difference;
        let requested = self
            .echo
            .blend(mid, short_side, self.width, echo, self.width_step);
        let side =
            requested * available / (available * available + requested * requested + 1e-12).sqrt();
        [mid + side, mid - side]
    }
}

#[cfg(test)]
mod tests;
