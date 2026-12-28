//! Module controller page 36. The panel parameters drive held control
//! voltages. Envelopes, keyboard pitch and the LFO modulate them downstream.
use super::{FilterCalibration, MAXIMUM_RESONANCE, network::Circuit};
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
    held: [f64; 6],
}

#[derive(Clone, Copy)]
pub(crate) struct FilterFrame {
    pub highpass_hz: f64,
    pub resonance: f64,
    pub four_pole: bool,
    pub(super) resonance_limit: f64,
    panel_octaves: f64,
    modulation_octaves: f64,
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
            VCF_CALIBRATION,
        ]) {
            *held += change * (f64::from(parameters[index]) - *held);
        }
        let [cutoff, resonance, envelope, highpass, tracking, early] = self.held;
        // Service adjustments 14 and 16 set independent spans and anchors.
        // Slew the change in log frequency without clearing the capacitors.
        let blend = |late: f64, first: f64| late + early * (first - late);
        let panel_octaves = blend(
            (cutoff - 0.4) * 500_f64.log2(),
            (cutoff - 0.5) * 200_f64.log2(),
        );
        // Simulation fits to the TP6 drawings, adjustments 17 and 23.
        let resonance_limit = blend(MAXIMUM_RESONANCE, 3.50);
        let modulation_octaves =
            blend(2.49, 2.93) * f64::from(parameters[FILTER_LFO_DEPTH]) * f64::from(lfo);
        // Preserve the previous upper estimate. Zero opens the HPF path.
        let corner_hz = 3000. * ((200_f64).powf(highpass) - 1.) / 199.;
        FilterFrame {
            highpass_hz: corner_hz,
            resonance,
            four_pole: parameters[FILTER_SLOPE] > 0.5,
            resonance_limit,
            panel_octaves,
            modulation_octaves,
            tracking,
            envelope_depth: 6. * envelope,
        }
    }
}

impl FilterFrame {
    pub fn with_calibration(mut self, profile: &FilterCalibration) -> Self {
        self.tracking *= profile.tracking_scale;
        self.panel_octaves *= profile.width_scale;
        self
    }

    pub fn cutoff_hz(self, key: u8, contour: f32) -> f64 {
        let key_octaves = (f64::from(key) - 60.) / 12.;
        let octaves = self.panel_octaves
            + self.modulation_octaves
            + self.tracking * key_octaves
            + self.envelope_depth * f64::from(contour);
        442. * octaves.exp2()
    }
}
