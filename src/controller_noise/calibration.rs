use super::{
    TICK_HZ, TICK_SECONDS,
    circuit::{Components, EarlyPreamp},
    regulator::GainControl,
};

/// TR8, early VR1 and revised BA662 adjustments for one module controller.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoiseCalibration {
    pub(super) source_ratio: f64,
    pub(super) source_step: f64,
    pub(super) control: GainControl,
    pub(super) preamp: EarlyPreamp,
}

impl Default for NoiseCalibration {
    fn default() -> Self {
        Self {
            source_ratio: 1.,
            source_step: 1.,
            control: GainControl::default(),
            preamp: EarlyPreamp::nominal(),
        }
    }
}

impl NoiseCalibration {
    /// Scale the source plateau relative to nominal, preserving spectral shape.
    pub fn with_source_ratio(mut self, ratio: f64) -> Option<Self> {
        if !(0.0..=4.).contains(&ratio) {
            return None;
        }
        self.source_ratio = ratio;
        Some(self)
    }

    /// Fit a single-pole source to two (Hz, nV/√Hz) measurements at TR8,
    /// before C5. Reject rising spectra and slopes steeper than one pole.
    pub fn with_source_spectrum(mut self, low: (f64, f64), high: (f64, f64)) -> Option<Self> {
        let (low_hz, low_density) = low;
        let (high_hz, high_density) = high;
        if !(0. < low_hz
            && low_hz < high_hz
            && high_hz < TICK_HZ / 2.
            && low_density >= high_density
            && high_density > 0.)
        {
            return None;
        }
        // Squared inverse response is 1 + k * 4 sin²(π f / fs).
        let frequency_term = |hz: f64| (2. * (std::f64::consts::PI * hz / TICK_HZ).sin()).powi(2);
        let ratio = (low_density / high_density).powi(2);
        let first = frequency_term(low_hz);
        let shape = (ratio - 1.) / (frequency_term(high_hz) - ratio * first);
        if !shape.is_finite() || shape < 0. {
            return None;
        }
        self.source_step = 2. / (1. + (1. + 4. * shape).sqrt());
        let density = low_density * 1e-9 * (1. + shape * first).sqrt();
        self.with_source_ratio(density * (TICK_HZ / 2.).sqrt() / Components::default().source_rms)
    }

    /// Small-signal IC3 voltage gain above the C6 corner, with the detector
    /// held at its reference voltage. The service-derived default is about 435.
    pub fn with_late_preamp_gain(mut self, volts_per_volt: f64) -> Option<Self> {
        if !(10.0..=2000.).contains(&volts_per_volt) {
            return None;
        }
        self.control.calibrated_bias_amps =
            Some(super::regulator::nominal_bias_amps(volts_per_volt));
        Some(self)
    }

    /// Effective differential offset (including bias loading) and buffer
    /// offset of the revised BA662. Both values are signed.
    pub fn with_ba662_offsets(
        mut self,
        input_microvolts: f64,
        buffer_millivolts: f64,
    ) -> Option<Self> {
        if !(-5000.0..=5000.).contains(&input_microvolts)
            || !(-100.0..=100.).contains(&buffer_millivolts)
        {
            return None;
        }
        self.control.input_offset_volts = input_microvolts * 1e-6;
        self.control.buffer_offset_volts = buffer_millivolts * 1e-3;
        Some(self)
    }

    /// Local magnitude of the fractional bias slope at the reference point,
    /// and measured C90 capacitance. Guard limits are numerical model bounds.
    pub fn with_gain_control(
        mut self,
        slope_per_volt: f64,
        detector_microfarads: f64,
    ) -> Option<Self> {
        if !(0.0..=20.).contains(&slope_per_volt) || !(1.0..=100.).contains(&detector_microfarads) {
            return None;
        }
        self.control.slope_per_volt = slope_per_volt;
        self.control.seconds_per_farad = TICK_SECONDS / (detector_microfarads * 1e-6);
        Some(self)
    }

    /// Estimate VR1 from simultaneous, unclipped NORMAL TP4 RMS readings
    /// on a mixed board pair. Assumes broadband excitation and the current
    /// early trim as the starting point. Run outside the audio callback.
    pub fn match_early_level(self, early_rms_volts: f64, late_rms_volts: f64) -> Option<Self> {
        if !(early_rms_volts > 0. && late_rms_volts > 0.) {
            return None;
        }
        let target = self.preamp.broadband_gain() * (late_rms_volts / early_rms_volts);
        let (mut low, mut high) = (0., 47e3);
        let gain = |ohms| EarlyPreamp::new(ohms).broadband_gain();
        if !(gain(high)..=gain(low)).contains(&target) {
            return None;
        }
        for _ in 0..32 {
            let mid = (low + high) / 2.;
            if gain(mid) > target {
                low = mid;
            } else {
                high = mid;
            }
        }
        self.with_early_trim_ohms((low + high) / 2.)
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
