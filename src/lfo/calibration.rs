//! Physical trims of the selected Whole-mode controller.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LfoCalibration {
    pub(super) speed: f64,
    pub(super) timing_farads: f64,
    pub(super) saw_injection: f64,
    pub(super) delay_scale: f64,
    pub(super) aperture_seconds: f64,
    pub(super) acquisition_seconds: f64,
    pub(super) leakage_volts_per_second: f64,
}

pub(super) const TRIP_FRACTION: f64 = 15. / (33. + 15.);
pub(super) const SAW_GAIN: f64 = 39. / 68.;
pub(super) const OPEN_FRACTION: f64 = 150. / (68. + 150.);

impl Default for LfoCalibration {
    fn default() -> Self {
        // Match both TP5 segments where the comparator switches at the trough.
        let fraction = TRIP_FRACTION * OPEN_FRACTION;
        Self {
            speed: 1.,
            timing_farads: 47e-9,
            saw_injection: fraction * (1. + SAW_GAIN) / (2. - fraction),
            delay_scale: 1.,
            aperture_seconds: super::oscillator::gate_aperture_seconds(),
            acquisition_seconds: 150. * 68e-9,
            leakage_volts_per_second: 0.,
        }
    }
}

impl LfoCalibration {
    /// Use the measured maximum rate, effective VR2 resistance and the
    /// delay to modulation onset at full travel. Bounds are model guards.
    pub fn from_trims(max_rate_hz: f64, saw_trim_ohms: f64, delay_seconds: f64) -> Option<Self> {
        if !(20.0..=60.).contains(&max_rate_hz)
            || !(0.0..=100e3).contains(&saw_trim_ohms)
            || !(1.0..=8.).contains(&delay_seconds)
        {
            return None;
        }
        Some(Self {
            speed: max_rate_hz / 40.,
            timing_farads: 47e-9,
            saw_injection: 39e3 / (150e3 + saw_trim_ohms),
            delay_scale: delay_seconds / 4.,
            ..Self::default()
        })
    }

    /// Change C8 with the bias trim held fixed. Leave at nominal when the
    /// supplied maximum rate already includes this capacitor's error.
    pub fn with_timing_capacitance_nf(mut self, capacitance_nf: f64) -> Option<Self> {
        if !(23.5..=94.).contains(&capacitance_nf) {
            return None;
        }
        self.timing_farads = capacitance_nf * 1e-9;
        Some(self)
    }

    /// Effective TR7 aperture, switch resistance and signed net leakage into C4.
    /// Guard ranges bound the integrator and do not describe part tolerances.
    pub fn with_sample_hold(
        mut self,
        aperture_us: f64,
        resistance_ohms: f64,
        leakage_pa: f64,
    ) -> Option<Self> {
        if !(1.0..=2000.).contains(&aperture_us)
            || !(10.0..=5000.).contains(&resistance_ohms)
            || !(-1000.0..=1000.).contains(&leakage_pa)
        {
            return None;
        }
        self.aperture_seconds = aperture_us * 1e-6;
        self.acquisition_seconds = resistance_ohms * 68e-9;
        self.leakage_volts_per_second = leakage_pa * 1e-12 / 68e-9;
        Some(self)
    }

    /// Adjustment 21 assuming a ten-division display at 10 ms per division.
    pub fn service_reference() -> Self {
        Self {
            speed: 30. / 40.,
            ..Self::default()
        }
    }
}
