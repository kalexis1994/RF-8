//! Retain the sweep geometry for nonlinear loads after the waveform selectors.
use super::integrator::{Integrator, RESET_VOLTS, Sweep};

#[derive(Clone, Copy)]
pub(crate) struct SelectorSample {
    pub volts: [f64; 2],
    sweeps: [Sweep; 2],
    slave_reset: bool,
}

impl SelectorSample {
    pub(super) fn new(volts: [f64; 2], master: Sweep, slave: Sweep, sync: bool) -> Self {
        Self {
            volts,
            sweeps: [master, slave],
            slave_reset: sync && master.start + master.cycles >= 1.,
        }
    }

    #[cfg(test)]
    pub fn ramp_window(start: f64, seconds: f64, sync: bool) -> Self {
        use super::{Tap, charging_current};
        let mut trigger = Integrator::default();
        trigger.advance(charging_current(1000.), 998e-6);
        let master = trigger.advance(charging_current(1000.), seconds);
        let mut core = Integrator::default();
        let current = charging_current(10000.);
        core.advance_with_flyback(current, start, 0.77e-6);
        let slave = core.advance_with_flyback(current, seconds, 0.77e-6);
        let selected = if sync {
            core.synchronized_mean(slave, master, Tap::Ramp)
        } else {
            slave.mean(Tap::Ramp)
        };
        Self::new([master.mean(Tap::Ramp), selected], master, slave, sync)
    }

    #[cfg(test)]
    pub fn held(volts: [f64; 2]) -> Self {
        Self::new(volts, Sweep::default(), Sweep::default(), false)
    }

    /// Return the voltage span only when the whole window is one rising line.
    pub fn rising_span(&self, channel: usize) -> Option<f64> {
        if channel == 1 && self.slave_reset {
            return None;
        }
        let sweep = self.sweeps[channel];
        sweep
            .flyback
            .rising_span(sweep.start, sweep.cycles)
            .map(|span| RESET_VOLTS * span)
    }

    /// Integrate a memoryless load over the same charge and return intervals
    /// as the VCO. The primitive is defined in volts and must vanish at zero.
    pub fn ramp_mean(&self, channel: usize, primitive: impl Fn(f64) -> f64 + Copy) -> f64 {
        let area = |phase| primitive(RESET_VOLTS * phase) / RESET_VOLTS;
        let [master, slave] = self.sweeps;
        if channel == 1 && self.slave_reset {
            // Evaluate on a scratch integrator. The real core already advanced.
            Integrator::default().synchronized_mean(slave, master, area)
        } else {
            self.sweeps[channel].mean(area)
        }
    }
}
