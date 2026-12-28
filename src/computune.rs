//! JP-8 service addendum p. 39. Each module contributes VCO-1 then VCO-2.
use crate::{oscillator::thermal::PitchDrift, voice::Voice};

const CORES: u8 = 16;
const NOMINAL_SECONDS: f64 = 3. / (2 * CORES) as f64;
// Service p. 24 gives the direction of the effect but no timing curve.
const SECONDS_PER_CENT: f64 = 0.0005;

#[derive(Clone, Copy, Default, PartialEq)]
enum Mode {
    #[default]
    Startup,
    Manual,
    Idle,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Computune {
    mode: Mode,
    step: u8,
    remaining_seconds: f64,
    fault: bool,
    expedite: bool,
}

impl Computune {
    /// 1..32 power-on, 33..48 button, 49..64 stopped at a faulty VCO.
    pub(crate) fn progress(self) -> u8 {
        if self.fault {
            return 49 + self.step % CORES;
        }
        match self.mode {
            Mode::Idle => 0,
            Mode::Startup => 1 + self.step,
            Mode::Manual => 33 + self.step,
        }
    }

    pub(crate) fn press(&mut self) {
        if self.fault {
            self.fault = false;
            self.next();
        } else if self.mode == Mode::Idle {
            *self = Self {
                mode: Mode::Manual,
                ..Self::default()
            };
        }
    }

    pub(crate) fn manual(self) -> bool {
        self.mode == Mode::Manual
    }

    pub(crate) fn accept_note(&mut self) -> bool {
        self.expedite = self.mode == Mode::Startup && !self.fault;
        !self.manual() && !self.fault
    }

    fn next(&mut self) {
        self.step += 1;
        if self.step == if self.manual() { CORES } else { 2 * CORES } {
            self.mode = Mode::Idle;
        }
    }

    pub(crate) fn advance(
        &mut self,
        voices: &mut [Voice; 8],
        drift: &[[PitchDrift; 2]; 8],
        hz: f32,
    ) {
        if self.mode == Mode::Idle || self.fault {
            return;
        }
        // Bound the startup shortcut even when a host renders from frame zero.
        for _ in 0..2 * CORES {
            if self.remaining_seconds <= 0. {
                let core = usize::from(self.step % CORES);
                let (module, side) = (core / 2, core % 2);
                let trim = &mut voices[module].oscillators.calibration[side];
                let initial = self.mode == Mode::Startup && self.step < CORES;
                let Some((solution, cents)) = trim.measure(drift[module][side], initial) else {
                    self.fault = true;
                    self.expedite = false;
                    return;
                };
                *trim = solution;
                self.remaining_seconds += NOMINAL_SECONDS + SECONDS_PER_CENT * cents.min(100.);
            }
            if !self.expedite {
                self.remaining_seconds -= 1. / f64::from(hz);
                if self.remaining_seconds > 1e-12 {
                    return;
                }
            }
            self.remaining_seconds = self.remaining_seconds.min(0.);
            self.next();
            if !self.expedite || self.mode == Mode::Idle {
                return;
            }
        }
    }
}

#[cfg(test)]
#[path = "computune_tests.rs"]
mod tests;
