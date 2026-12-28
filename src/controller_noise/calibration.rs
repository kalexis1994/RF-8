use super::circuit::EarlyPreamp;

/// Module controller adjustments for the selected TR8 and early VR1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoiseCalibration {
    pub(super) source_ratio: f64,
    pub(super) preamp: EarlyPreamp,
}

impl Default for NoiseCalibration {
    fn default() -> Self {
        Self {
            source_ratio: 1.,
            preamp: EarlyPreamp::nominal(),
        }
    }
}

impl NoiseCalibration {
    /// Set the measured white-noise RMS ratio at the preamp input.
    pub fn with_source_ratio(mut self, ratio: f64) -> Option<Self> {
        if !(0.0..=4.).contains(&ratio) {
            return None;
        }
        self.source_ratio = ratio;
        Some(self)
    }

    /// Set the effective series resistance of the early 47 kΩ VR1 rheostat.
    pub fn with_early_trim_ohms(mut self, resistance: f64) -> Option<Self> {
        if !(0.0..=47e3).contains(&resistance) {
            return None;
        }
        self.preamp = EarlyPreamp::new(resistance);
        Some(self)
    }
}
