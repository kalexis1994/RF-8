//! IC29A and the linear part of the jack board IC1 summing amplifiers.
//! Return the contribution in volts. The board applies limits after summing.
mod overload;
#[cfg(test)]
mod overload_tests;
const VOICE_SECONDS: f64 = 100e3 * 15e-12;
const BUS_SECONDS: f64 = 47e3 * 22e-12;
const SUMMING_GAIN: f64 = 47e3 / 68e3;
pub(super) const TP6_OHMS: f64 = 100e3 * 68e3 / (68e3 + 2.2e3);

#[derive(Clone, Copy)]
pub(crate) struct OutputRates {
    seconds: f64,
    voice_decay: f64,
    bus_decay: f64,
    coupling: f64,
}

impl OutputRates {
    pub fn new(seconds: f64) -> Self {
        let voice_decay = (-seconds / VOICE_SECONDS).exp();
        let bus_decay = (-seconds / BUS_SECONDS).exp();
        Self {
            seconds,
            voice_decay,
            bus_decay,
            coupling: VOICE_SECONDS * (voice_decay - bus_decay) / (VOICE_SECONDS - BUS_SECONDS),
        }
    }
}

#[derive(Default, Clone, Copy)]
pub(super) struct Output {
    pub tp6_volts: f64,
    bus_volts: f64,
}

impl Output {
    pub fn settled(&self) -> bool {
        self.tp6_volts.abs() < 1e-18 && self.bus_volts.abs() < 1e-18
    }

    pub fn advance(&mut self, amps: f64, rates: OutputRates) -> f64 {
        // Exact zero-order hold response of two unequal cascaded RC poles.
        let target = TP6_OHMS * amps;
        if overload::limited(self.tp6_volts, target) {
            self.advance_limited(target, rates.seconds);
        } else {
            self.advance_linear(target, rates);
        }
        self.bus_volts
    }

    fn advance_linear(&mut self, target: f64, rates: OutputRates) {
        let error = self.tp6_volts - target;
        self.tp6_volts = target + error * rates.voice_decay;
        self.bus_volts = self.bus_volts * rates.bus_decay
            - SUMMING_GAIN * ((1. - rates.bus_decay) * target + rates.coupling * error);
    }
}
