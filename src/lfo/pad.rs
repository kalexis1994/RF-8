//! Sheet 18, the auxiliary performance LFO. This path taps AN-8
//! ahead of the program delay and has its own VCO and VCF depth controls.
use crate::{
    bipolar::{THERMAL_PAIR_VOLTS, pair_current},
    parameters::*,
};

const CAPACITANCE: f64 = 2.2e-6;
const MAX_TAIL_AMPS: f64 = (15. - 2. * 0.6) / 100e3;
const PITCH_GAIN: f64 = 50. / 51. * 47. / (220. + 1.);
const DIFFERENTIAL_DIVIDER: f64 = 1. / 331.;

pub(super) struct PadRates {
    discharge: f64,
    recharge: f64,
    filter_gain: f64,
    pitch_depth: f64,
    measured: bool,
}

impl PadRates {
    pub fn new(parameters: &Parameters, seconds: f64) -> Self {
        // VR4 is stored as its contribution to the C5 time constant.
        let rise = 3.3e3 * CAPACITANCE + f64::from(parameters[PAD_RISE_SECONDS]);
        let decay = 100. * CAPACITANCE;
        let filter = f64::from(parameters[PAD_VCF_DEPTH]);
        // R39 feeds VR8. R11 loads the wiper into the IC4 virtual ground.
        let lower = 50. * filter;
        let loaded = lower * 47. / (lower + 47.);
        let filter_gain = loaded / (1. + 50. - lower + loaded) * 100. / 101.;
        Self {
            discharge: -(-seconds / rise).exp_m1(),
            recharge: -(-seconds / decay).exp_m1(),
            filter_gain,
            pitch_depth: f64::from(parameters[PAD_VCO_DEPTH]),
            measured: parameters[PAD_PITCH_PROFILE] > 0.5,
        }
    }
}

#[derive(Default)]
pub(super) struct Pad {
    // Supply minus V(C5). An unpressed pad starts with a charged capacitor.
    discharged_volts: f64,
}

#[derive(Default)]
pub(crate) struct Output {
    pub pitch_octaves: f32,
    pub filter_volts: f64,
}

impl Pad {
    pub fn advance(&mut self, rates: &PadRates, pressed: bool, send_volts: f64) -> Output {
        if pressed {
            self.discharged_volts += (15. - self.discharged_volts) * rates.discharge;
        } else {
            self.discharged_volts *= 1. - rates.recharge;
            if self.discharged_volts < 1e-12 {
                self.discharged_volts = 0.;
            }
        }
        // Two forward drops between C5 and R14. TR2 steers the shared
        // current, IC5 converts differential collector current to voltage.
        let amps = ((self.discharged_volts - 1.2) / 100e3).max(0.);
        if amps == 0. {
            return Output::default();
        }
        let normalized_drive = DIFFERENTIAL_DIVIDER / THERMAL_PAIR_VOLTS;
        // The oscillator uses downstream polarity. AN-8 precedes IC16.
        let steering = pair_current(-send_volts * normalized_drive);
        let output_volts = 100e3 * amps * steering;
        let pitch = if rates.measured {
            // Reid reported extrema on one instrument without a trace.
            // Fit span and center at the nominal ±5 V square only.
            let wave = steering / pair_current(5. * normalized_drive);
            (amps / MAX_TAIL_AMPS) * (0.5 + 9.5 * wave) / 12.
        } else {
            output_volts * PITCH_GAIN
        };
        Output {
            pitch_octaves: (pitch * rates.pitch_depth) as f32,
            filter_volts: output_volts * rates.filter_gain,
        }
    }
}
