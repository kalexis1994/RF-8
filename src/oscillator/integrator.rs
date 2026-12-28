//! Module board A1/A2, service drawing 12. The two feedback capacitors
//! C6A and C23A store charge. TR2A and TR8A are ideal switches here.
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

impl Tap {
    // Primitive in volts × cycles, evaluated between reset events.
    pub fn integral(self, phase: f64) -> f64 {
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
    fn area(self, start: f64, cycles: f64) -> f64 {
        let end = start + cycles;
        end.floor() * self.integral(1.) + self.integral(end.fract()) - self.integral(start)
    }
}

#[derive(Default, Clone, Copy)]
pub struct Integrator {
    charge_coulombs: f64,
}

#[derive(Clone, Copy)]
pub struct Sweep {
    pub start: f64,
    pub cycles: f64,
}

impl Integrator {
    pub fn advance(&mut self, current_amperes: f64, seconds: f64) -> Sweep {
        let start = self.charge_coulombs / RESET_COULOMBS;
        let cycles = current_amperes * seconds / RESET_COULOMBS;
        self.charge_coulombs = (start + cycles).fract() * RESET_COULOMBS;
        Sweep { start, cycles }
    }
    /// Partition the slave's integral at every master reset. Identical
    /// complete master periods are evaluated once, bounding work at high FM.
    pub fn synchronized_mean(&mut self, slave: Sweep, master: Sweep, tap: Tap) -> f64 {
        let master_end = master.start + master.cycles;
        if master_end < 1. {
            return slave.mean(tap);
        }
        let ratio = slave.cycles / master.cycles;
        let initial_cycles = (1. - master.start) * ratio;
        let tail_cycles = master_end.fract() * ratio;
        let complete_intervals = master_end.floor() - 1.;
        self.charge_coulombs = tail_cycles.fract() * RESET_COULOMBS;
        (tap.area(slave.start, initial_cycles)
            + complete_intervals * tap.area(0., ratio)
            + tap.area(0., tail_cycles))
            / slave.cycles
    }
}

impl Sweep {
    pub fn mean(self, tap: Tap) -> f64 {
        tap.area(self.start, self.cycles) / self.cycles
    }
}
