//! Module board A1/A2, service drawing 12. The two feedback capacitors
//! C6A and C23A store charge. TR2A and TR8A control flyback.
use super::flyback::Flyback;
use super::tables::{FOLD_PHASE, SHAPER};

pub const CAPACITANCE_FARADS: f64 = 1_000e-12;
pub const RESET_VOLTS: f64 = 13. * 10_000. / (3_000. + 10_000.);
const RESET_COULOMBS: f64 = CAPACITANCE_FARADS * RESET_VOLTS;

#[derive(Clone, Copy)]
pub enum Tap {
    Triangle,
    Ramp,
    Pulse(f64),
    SineJunction,
    Noise(f64),
}

pub(super) trait PhaseIntegral: Copy {
    fn integral(self, phase: f64) -> f64;
}

impl<F: Fn(f64) -> f64 + Copy> PhaseIntegral for F {
    fn integral(self, phase: f64) -> f64 {
        self(phase)
    }
}

impl PhaseIntegral for Tap {
    // Primitive in volts × cycles, evaluated between reset events.
    fn integral(self, phase: f64) -> f64 {
        match self {
            Self::Triangle => {
                let distance = phase - 0.5;
                10. * (0.25 + distance * distance.abs())
            }
            Self::Ramp => 0.5 * RESET_VOLTS * phase * phase,
            Self::Pulse(duty) => RESET_VOLTS * phase.min(duty),
            Self::Noise(volts) => volts * phase,
            Self::SineJunction => {
                let segments = SHAPER.len() - 1;
                let (offset, span, base) = if phase < FOLD_PHASE {
                    (phase, FOLD_PHASE, 0.)
                } else {
                    (phase - FOLD_PHASE, 1. - FOLD_PHASE, 1.)
                };
                let step = span / (segments / 2) as f64;
                let position = (base + offset / span) * (segments / 2) as f64;
                let index = (position as usize).min(segments - 1);
                let fraction = position - index as f64;
                let (left, area) = SHAPER[index];
                let right = SHAPER[index + 1].0;
                area + fraction * (left + 0.5 * fraction * (right - left)) * step
            }
        }
    }
}

#[derive(Default, Clone, Copy)]
pub struct Integrator {
    charge_coulombs: f64,
    returning: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Sweep {
    pub start: f64,
    pub cycles: f64,
    pub(super) flyback: Flyback,
}

impl Integrator {
    pub(super) fn set_initial_charge(&mut self, fraction: f64) {
        self.charge_coulombs = fraction * RESET_COULOMBS;
        self.returning = false;
    }

    #[cfg(test)]
    pub fn advance(&mut self, current_amperes: f64, seconds: f64) -> Sweep {
        self.advance_with_flyback(current_amperes, seconds, 0.)
    }

    pub fn advance_with_flyback(
        &mut self,
        current_amperes: f64,
        seconds: f64,
        flyback_seconds: f64,
    ) -> Sweep {
        let (flyback, cycles) = if flyback_seconds == 0. {
            (
                Flyback::default(),
                current_amperes * seconds / RESET_COULOMBS,
            )
        } else {
            let (flyback, frequency) =
                Flyback::period(current_amperes / RESET_COULOMBS, flyback_seconds);
            (flyback, frequency * seconds)
        };
        // Remap voltage and direction when pitch or flyback changes mid-cycle.
        let start = flyback.phase(self.charge_coulombs / RESET_COULOMBS, self.returning);
        self.store(flyback, start + cycles);
        Sweep {
            start,
            cycles,
            flyback,
        }
    }

    fn store(&mut self, flyback: Flyback, phase: f64) {
        let (charge, returning) = flyback.charge(phase.fract());
        self.charge_coulombs = charge * RESET_COULOMBS;
        self.returning = returning;
    }

    pub fn synchronized_mean(
        &mut self,
        slave: Sweep,
        master: Sweep,
        tap: impl PhaseIntegral,
    ) -> f64 {
        let master_end = master.start + master.cycles;
        if master_end < 1. {
            return slave.mean(tap);
        }
        let ratio = slave.cycles / master.cycles;
        let initial_cycles = (1. - master.start) * ratio;
        let tail_cycles = master_end.fract() * ratio;
        let mut complete = master_end.floor() - 1.;
        let flyback = slave.flyback;
        let mut area = flyback.area(tap, slave.start, initial_cycles);
        let mut start = slave.reset_phase(initial_cycles);
        if !flyback.is_instant() {
            // Partial returns depend on the previous voltage. Bound work
            // for ultrasonic cross modulation, then repeat the last interval.
            for _ in 0..8 {
                if complete == 0. {
                    break;
                }
                area += flyback.area(tap, start, ratio);
                start = flyback.phase(flyback.charge((start + ratio).fract()).0, true);
                complete -= 1.;
            }
        }
        if complete > 0. {
            area += complete * flyback.area(tap, start, ratio);
        }
        self.store(flyback, start + tail_cycles);
        (area + flyback.area(tap, start, tail_cycles)) / slave.cycles
    }
}

impl Sweep {
    pub fn reset_phase(self, elapsed_cycles: f64) -> f64 {
        let (charge, _) = self.flyback.charge((self.start + elapsed_cycles).fract());
        self.flyback.phase(charge, true)
    }

    pub fn mean(self, tap: impl PhaseIntegral) -> f64 {
        self.flyback.area(tap, self.start, self.cycles) / self.cycles
    }
}
