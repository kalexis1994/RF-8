//! Fixed physical voice settings, independent of patch memory.
const NOMINAL_CAPACITANCE_NF: f64 = 68.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnvelopeCalibration {
    pub(super) speed: f64,
    pub(super) charging_rail_volts: f64,
    pub(super) attack_span: f64,
    measured_rates: Option<[f64; 6]>,
}

impl Default for EnvelopeCalibration {
    fn default() -> Self {
        Self::from_components(NOMINAL_CAPACITANCE_NF, 1., 15.).unwrap()
    }
}

impl EnvelopeCalibration {
    /// C59 or C56, effective COM time multiplier and charging asymptote.
    /// Limits guard the numerical model, they are not part tolerances.
    pub fn from_components(
        capacitance_nf: f64,
        time_multiplier: f64,
        charging_rail_volts: f64,
    ) -> Option<Self> {
        if !(34.0..=136.).contains(&capacitance_nf)
            || !(0.5..=2.).contains(&time_multiplier)
            || !(10.1..=30.).contains(&charging_rail_volts)
        {
            return None;
        }
        Some(Self {
            speed: NOMINAL_CAPACITANCE_NF / (capacitance_nf * time_multiplier),
            charging_rail_volts,
            attack_span: -(-super::PEAK_VOLTS / charging_rail_volts).ln_1p(),
            measured_rates: None,
        })
    }

    /// Reproduce the six-second attack of service adjustment 20 at nominal capacitance.
    pub fn service_reference() -> Self {
        Self::from_components(NOMINAL_CAPACITANCE_NF, 6. / 5., 15.).unwrap()
    }

    /// Replace the estimated MOD transfer with time_off / time_on on
    /// successive Cs, MIDI 36 through 96. Interpolate in log rate.
    pub fn with_key_follow_rates(mut self, rates: [f64; 6]) -> Option<Self> {
        if !rates.iter().all(|rate| (0.01..=16.).contains(rate)) {
            return None;
        }
        self.measured_rates = Some(rates);
        Some(self)
    }

    pub(super) fn key_rate(self, key: u8) -> f64 {
        let octaves = f64::from(key.clamp(36, 96) - 36) / 12.;
        if let Some(rates) = self.measured_rates {
            let left = (octaves as usize).min(4);
            return rates[left] * (rates[left + 1] / rates[left]).powf(octaves - left as f64);
        }
        // IC30 range cancellation. The keyboard zero is provisional.
        let keyboard_volts = octaves - 2.;
        let threshold_volts = (56. * keyboard_volts + 27. * 15.) / 83.;
        grounded_fraction(threshold_volts)
    }
}

// Effective MOD duty for IC38/TR28 or IC35/TR27. Normalize the RC
// ramp to the annotated 7.5 V peak at 35 us on the controller drawing.
fn grounded_fraction(threshold_volts: f64) -> f64 {
    const PERIOD_US: f64 = 35.;
    const TIME_CONSTANT_US: f64 = 8.2 * 3.3;
    let normalized_peak = -(-PERIOD_US / TIME_CONSTANT_US).exp_m1();
    let crossing_us = -TIME_CONSTANT_US * (-threshold_volts / 7.5 * normalized_peak).ln_1p();
    (crossing_us / PERIOD_US).clamp(0., 1.)
}
