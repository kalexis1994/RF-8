//! Per-voice IC28 input balance and large-signal transfer.
use super::{Level, NOMINAL_LEVEL_TRIM_OHMS, control::EnvelopeBias, output::TP6_OHMS};
use crate::bipolar::THERMAL_PAIR_VOLTS;

const INPUT_RATIO: f64 = 470. / 100470.;

/// Physical VR17 and VR18 settings with IC28 matching and optional peak fit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AmplifierCalibration {
    pub(super) envelope: EnvelopeBias,
    pub(super) offset_volts: f64,
    pub(super) inverse_scale: f64,
    pub(super) current_ratio: f64,
}

impl Default for AmplifierCalibration {
    fn default() -> Self {
        Self::from_trims(NOMINAL_LEVEL_TRIM_OHMS, 0.5, 0.).unwrap()
    }
}

impl AmplifierCalibration {
    /// VR17 wiper runs from -15 V to +15 V. The offset is referred to
    /// pin 3 relative to pin 2. Use this when the offset includes loading.
    pub fn from_trims(level_ohms: f64, balance: f64, input_offset_uv: f64) -> Option<Self> {
        Self::from_device(level_ohms, balance, input_offset_uv, 0., 0.)
    }

    /// Use intrinsic offset and separate DC currents in nA drawn into
    /// pins 3 and 2. At DC the selected coupling capacitor is open.
    pub fn from_device(
        level_ohms: f64,
        balance: f64,
        input_offset_uv: f64,
        pin3_na: f64,
        pin2_na: f64,
    ) -> Option<Self> {
        if !(0.0..=47000.).contains(&level_ohms)
            || !(0.0..=1.).contains(&balance)
            || !(-2000.0..=2000.).contains(&input_offset_uv)
            || ![pin3_na, pin2_na]
                .iter()
                .all(|current| (-1000.0..=1000.).contains(current))
        {
            return None;
        }
        let source = 4.7e6 + 100e3 * balance * (1. - balance);
        let balance_volts = 15. * (2. * balance - 1.) * 470. / (source + 470.);
        let bias_volts = 1e-9 * (pin2_na * 470. - pin3_na * 470. * source / (source + 470.));
        Some(Self {
            envelope: EnvelopeBias::new(level_ohms),
            offset_volts: input_offset_uv * 1e-6 + balance_volts + bias_volts,
            inverse_scale: THERMAL_PAIR_VOLTS.recip(),
            current_ratio: 1.,
        })
    }

    /// Fit two centered, settled peak readings at the same measured LM-39
    /// and TP7 = 10 V. Input is measured before R160/R161. Supply the TP6
    /// peak at this input and then at twice this input, with VR17 nulled.
    pub fn with_ic28_peaks(
        mut self,
        lm39_volts: f64,
        input_peak: f64,
        tp6_peak: f64,
        tp6_double: f64,
    ) -> Option<Self> {
        if !(0.1..=15.).contains(&lm39_volts)
            || !(0.01..=6.).contains(&input_peak)
            || !(0.001..=12.).contains(&tp6_peak)
            || !(tp6_peak..=12.).contains(&tp6_double)
        {
            return None;
        }
        // tanh(2x) = 2 tanh(x) / (1 + tanh²(x)). Reject nearly linear
        // or clipped readings, which cannot identify a reliable scale.
        let squared = 2. * tp6_peak / tp6_double - 1.;
        if !(0.001..=0.9).contains(&squared) {
            return None;
        }
        let fraction = squared.sqrt();
        let scale = input_peak * INPUT_RATIO / fraction.atanh();
        let nominal_bias = Level::from_lm39(lm39_volts).0 * self.envelope.amps(1.);
        let ratio = tp6_peak / (TP6_OHMS * fraction * nominal_bias);
        if !(0.5..=2.).contains(&(scale / THERMAL_PAIR_VOLTS)) || !(0.5..=2.).contains(&ratio) {
            return None;
        }
        self.inverse_scale = scale.recip();
        self.current_ratio = ratio;
        Some(self)
    }
}
