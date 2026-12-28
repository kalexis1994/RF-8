use super::{network::*, transconductance::DifferentialPair};

const NOMINAL_SCALES: [f64; 4] = [FIRST_SCALE, OTHER_SCALE, OTHER_SCALE, OTHER_SCALE];

/// A physical voice profile, independent of the selected patch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilterCalibration {
    tune_ratio: f64,
    pub(super) tracking_scale: f64,
    pub(super) width_scale: f64,
    pub(super) feedback_gain: Option<f64>,
    pub(super) highpass_offset_volts: f64,
    pub(super) resonance_offset_volts: f64,
    pole_rates: [f64; 4],
    pub(super) pairs: [DifferentialPair; 4],
    pub(super) highpass_rate: f64,
    pub(super) control_curves: Option<ControlCurves>,
}

impl Default for FilterCalibration {
    fn default() -> Self {
        Self {
            tune_ratio: 1.,
            tracking_scale: 1.,
            width_scale: 1.,
            feedback_gain: None,
            highpass_offset_volts: 0.,
            resonance_offset_volts: 0.,
            pairs: NOMINAL_SCALES.map(|scale| DifferentialPair {
                scale,
                imbalance: 0.,
            }),
            pole_rates: [FIRST_RATE_RATIO, 1., 1., 1.],
            highpass_rate: 1.,
            control_curves: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ControlCurves {
    pub highpass_hz: [f64; 9],
    pub feedback_fraction: [f64; 9],
}

impl FilterCalibration {
    /// Supply isolated HPF corners and relative feedback at 1/8-travel
    /// intervals, including bypass and full scale. Measured corners include
    /// the fitted C45, so its capacitance correction is skipped.
    pub fn with_control_curves(
        mut self,
        highpass_hz: [f64; 9],
        feedback_fraction: [f64; 9],
    ) -> Option<Self> {
        let valid =
            |points: &[f64; 9]| points[0] == 0. && points.windows(2).all(|pair| pair[0] <= pair[1]);
        if !valid(&highpass_hz)
            || !valid(&feedback_fraction)
            || !(0.0..=20_000.).contains(&highpass_hz[8])
            || highpass_hz[8] == 0.
            || feedback_fraction[8] != 1.
        {
            return None;
        }
        self.control_curves = Some(ControlCurves {
            highpass_hz,
            feedback_fraction,
        });
        Some(self)
    }

    /// Equivalent settings of VR20, VR16 and VR14. Feedback above four
    /// is reserved for experiments with the workshop oscillation procedure.
    pub fn from_service_trims(
        tune_cents: f64,
        tracking_scale: f64,
        feedback_gain: f64,
    ) -> Option<Self> {
        if !(-1200.0..=1200.).contains(&tune_cents)
            || !(0.5..=1.5).contains(&tracking_scale)
            || !(0.0..=4.5).contains(&feedback_gain)
        {
            return None;
        }
        Some(Self {
            tune_ratio: (tune_cents / 1200.).exp2(),
            tracking_scale,
            feedback_gain: Some(feedback_gain),
            ..Self::default()
        })
    }

    /// VR19 scales only the panel travel around the 442 Hz tuning point.
    /// Supply the measured octave span divided by the nominal octave span.
    pub fn with_width_scale(mut self, scale: f64) -> Option<Self> {
        if !(0.5..=1.5).contains(&scale) {
            return None;
        }
        self.width_scale = scale;
        Some(self)
    }

    /// Signed equivalent input errors in microvolts. Positive IC26A error
    /// increases the sensed high-pass voltage. Positive IC25A error adds
    /// current at the first pole. The two BA662 offsets are independent.
    pub fn with_ba662_offsets_uv(
        mut self,
        ic26_highpass: f64,
        ic25_resonance: f64,
    ) -> Option<Self> {
        let permitted = -2000.0..=2000.;
        if !permitted.contains(&ic26_highpass) || !permitted.contains(&ic25_resonance) {
            return None;
        }
        self.highpass_offset_volts = ic26_highpass * 1e-6 * HIGH_PASS_DIVISOR;
        self.resonance_offset_volts = ic25_resonance * 1e-6 * RETURN_DIVISOR;
        Some(self)
    }

    /// Enter C45A followed by C47A, C48A, C50A and C49A in signal order.
    /// The accepted range bounds the solver and is not a parts tolerance.
    pub fn with_capacitances_pf(mut self, highpass: f64, poles: [f64; 4]) -> Option<Self> {
        if !(340.0..=1360.).contains(&highpass) || !poles.iter().all(|c| (120.0..=480.).contains(c))
        {
            return None;
        }
        // At fixed bias, integrator rate is gm * divider / capacitance.
        self.highpass_rate = HIGH_PASS_FARADS / (highpass * 1e-12);
        self.pole_rates = poles.map(|pf| POLE_FARADS / (pf * 1e-12));
        self.pole_rates[0] *= FIRST_RATE_RATIO;
        Some(self)
    }

    /// Relative saturation voltage and signed quiescent current imbalance
    /// for IC27 stages 1..4. Refer signs to the alternating state convention.
    /// Bounds are numerical limits, independent of any production tolerance.
    pub fn with_ir3109_transfer(
        mut self,
        scale_ratios: [f64; 4],
        imbalances: [f64; 4],
    ) -> Option<Self> {
        for (index, pair) in self.pairs.iter_mut().enumerate() {
            if !(0.5..=2.).contains(&scale_ratios[index])
                || !(-0.1..=0.1).contains(&imbalances[index])
            {
                return None;
            }
            pair.scale = NOMINAL_SCALES[index] * scale_ratios[index];
            pair.imbalance = imbalances[index];
        }
        Some(self)
    }

    pub(super) fn steps(&self, circuit: Circuit, hz: f64) -> [f64; 4] {
        let shared_rate = circuit.prewarp(hz * self.tune_ratio);
        self.pole_rates.map(|ratio| shared_rate * ratio)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_measurements_and_scales_individual_poles() {
        for (tune, tracking, gain) in [(f64::NAN, 1., 3.8), (0., f64::INFINITY, 4.), (0., 1., 4.6)]
        {
            assert!(FilterCalibration::from_service_trims(tune, tracking, gain).is_none());
        }
        let baseline = FilterCalibration::default();
        assert!(baseline.with_capacitances_pf(0., [240.; 4]).is_none());
        assert!(
            baseline
                .with_capacitances_pf(680., [240., f64::NAN, 240., 240.])
                .is_none()
        );
        let profile = baseline
            .with_capacitances_pf(340., [240., 240., 480., 240.])
            .unwrap();
        let circuit = Circuit::new(1. / 192000.);
        let expected = baseline.steps(circuit, 440.);
        let measured = profile.steps(circuit, 440.);
        assert!((profile.highpass_rate - 2.).abs() < 1e-12);
        for index in 0..4 {
            let ratio = if index == 2 { 0.5 } else { 1. };
            assert!((measured[index] / expected[index] - ratio).abs() < 1e-12);
        }
    }
}
