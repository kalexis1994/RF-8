//! Module controller page 36. The panel parameters drive held control
//! voltages. Envelopes, keyboard pitch and the LFO modulate them downstream.
use super::network::Circuit;
use crate::parameters::*;

#[derive(Clone, Copy)]
pub(crate) struct FilterCoefficients {
    pub circuit: Circuit,
    panel_change: f64,
}

impl FilterCoefficients {
    pub fn new(sample_rate_hz: f32) -> Self {
        // R115/C16, R124/C18, R149/C25, R131/C19 and R158/C35.
        let seconds = f64::from(sample_rate_hz).recip();
        Self {
            circuit: Circuit::new(seconds / crate::oscillator::SUBSTEPS as f64),
            panel_change: -(-seconds / 0.010).exp_m1(),
        }
    }
}

#[derive(Default, Clone, Copy)]
pub(crate) struct Panel {
    initialized: bool,
    held: [f64; 5],
}

#[derive(Clone, Copy)]
pub(crate) struct FilterFrame {
    pub highpass_hz: f64,
    pub resonance: f64,
    pub four_pole: bool,
    base_octaves: f64,
    tracking: f64,
    envelope_depth: f64,
}

impl Panel {
    pub fn advance(
        &mut self,
        parameters: &Parameters,
        coefficients: &FilterCoefficients,
        lfo: f32,
    ) -> FilterFrame {
        let change = if self.initialized {
            coefficients.panel_change
        } else {
            1.
        };
        self.initialized = true;
        for (held, index) in self.held.iter_mut().zip([
            FILTER_CUTOFF,
            RESONANCE,
            FILTER_ENVELOPE_DEPTH,
            HIGHPASS_CUTOFF,
            KEYBOARD_TRACKING,
        ]) {
            *held += change * (f64::from(parameters[index]) - *held);
        }
        let [cutoff, resonance, envelope, highpass, tracking] = self.held;
        // Late adjustment 14 gives 50 Hz and 25 kHz with auxiliary bias.
        // Adjustment 16 fixes the zero-modulation intercept independently.
        let cutoff_octaves = (cutoff - 0.4) * 500_f64.log2();
        // Late TP6 square-wave swing, adjustment 23.
        let modulation_octaves = 2.49 * f64::from(parameters[FILTER_LFO_DEPTH]) * f64::from(lfo);
        // Preserve the previous upper estimate. Zero opens the HPF path.
        let corner_hz = 3000. * ((200_f64).powf(highpass) - 1.) / 199.;
        FilterFrame {
            highpass_hz: corner_hz,
            resonance,
            four_pole: parameters[FILTER_SLOPE] > 0.5,
            base_octaves: cutoff_octaves + modulation_octaves,
            tracking,
            envelope_depth: 6. * envelope,
        }
    }
}

impl FilterFrame {
    pub fn with_tracking_scale(mut self, scale: f64) -> Self {
        self.tracking *= scale;
        self
    }

    pub fn cutoff_hz(self, key: u8, contour: f32) -> f64 {
        let key_octaves = (f64::from(key) - 60.) / 12.;
        let octaves = self.base_octaves
            + self.tracking * key_octaves
            + self.envelope_depth * f64::from(contour);
        442. * octaves.exp2()
    }
}
