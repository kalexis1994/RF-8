//! VR13 and VR15 set pulse plateau currents at the ends of SOURCE MIX.
use super::{FEEDBACK_OHMS, Port, controller::emitter_drive};
use crate::bipolar::THERMAL_PAIR_VOLTS;

const THERMAL_VOLTS: f64 = THERMAL_PAIR_VOLTS * 0.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct BiasPath {
    resistance: f64,
    translation: f64,
}

impl BiasPath {
    fn new(trim_ohms: f64) -> Self {
        let resistance = 22e3 + trim_ohms;
        Self {
            resistance,
            translation: THERMAL_VOLTS * (resistance / 27e3).ln(),
        }
    }

    pub(super) fn service(volts: f64, channel: usize) -> Self {
        let current = 10. / (FEEDBACK_OHMS * Port::pulse(channel).fraction(10.));
        let junction = 0.6 + THERMAL_VOLTS * (current / 100e-6).ln();
        Self::new(((volts - junction) / current - 22e3).clamp(0., 10e3))
    }

    pub(super) fn amps(self, volts: f64) -> f64 {
        emitter_drive(volts + self.translation) / self.resistance
    }
}

/// Physical voice level trims. Default follows the service adjustment for
/// the active controller. Explicit trim settings remain fixed across patches.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MixerCalibration {
    pub(super) paths: Option<[BiasPath; 2]>,
    pub(super) offsets: [f64; 2],
}

impl MixerCalibration {
    pub fn with_trim_ohms(mut self, vr13: f64, vr15: f64) -> Option<Self> {
        let trims = [vr13, vr15];
        if !trims.iter().all(|v| (0.0..=10e3).contains(v)) {
            return None;
        }
        self.paths = Some(trims.map(BiasPath::new));
        Some(self)
    }

    /// Signed effective differential input errors at IC8 and IC15.
    pub fn with_offsets_microvolts(mut self, first: f64, second: f64) -> Option<Self> {
        let offsets = [first, second];
        if !offsets.iter().all(|v| (-5000.0..=5000.).contains(v)) {
            return None;
        }
        self.offsets = offsets.map(|v| v * 1e-6);
        Some(self)
    }
}
