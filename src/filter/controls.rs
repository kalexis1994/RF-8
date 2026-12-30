//! Module controller page 36. The panel parameters drive held control
//! voltages. Envelopes, keyboard pitch and the LFO modulate them downstream.
use super::network::{HIGH_PASS_FARADS, HIGH_PASS_SCALE};
use super::{FilterCalibration, MAXIMUM_RESONANCE, network::Circuit};
use crate::parameters::*;
use std::f64::consts::TAU;

include!(concat!(env!("OUT_DIR"), "/filter_bias.rs"));

fn interpolate(position: f64, count: usize, sample: impl Fn(usize) -> f64) -> f64 {
    let address = position.clamp(0., 1.) * (count - 1) as f64;
    let index = (address as usize).min(count - 2);
    let low = sample(index);
    low + (address - index as f64) * (sample(index + 1) - low)
}

pub(super) fn highpass_corner(position: f64) -> f64 {
    interpolate(position, BIAS.len(), |i| BIAS[i][0]) / (TAU * HIGH_PASS_SCALE * HIGH_PASS_FARADS)
}

pub(super) fn feedback_fraction(position: f64) -> f64 {
    interpolate(position, BIAS.len(), |i| BIAS[i][2])
}

#[derive(Clone, Copy)]
pub(crate) struct FilterCoefficients {
    pub circuit: Circuit,
    panel_change: f64,
    highpass_change: f64,
    scanned_highpass_change: f64,
}

impl FilterCoefficients {
    pub fn new(sample_rate_hz: f32) -> Self {
        // R115/C16, R124/C18, R149/C25, R131/C19 and R158/C35.
        let seconds = f64::from(sample_rate_hz).recip();
        Self {
            circuit: Circuit::new(seconds / crate::oscillator::SUBSTEPS as f64),
            panel_change: -(-seconds / 0.010).exp_m1(),
            highpass_change: -(-seconds / HIGH_PASS_SECONDS).exp_m1(),
            scanned_highpass_change: -(-seconds / SCANNED_HIGH_PASS_SECONDS).exp_m1(),
        }
    }
}

#[derive(Default, Clone, Copy)]
pub(crate) struct Panel {
    initialized: bool,
    held: [f64; 8],
}

#[derive(Clone, Copy)]
pub(crate) struct FilterFrame {
    pub highpass_hz: f64,
    highpass_position: f64,
    resonance_position: f64,
    pub(super) spread: f64,
    pub(super) voice: usize,
    pub resonance: f64,
    pub(super) tap_index: usize,
    pub(super) resonance_limit: f64,
    panel_octaves: f64,
    octaves_per_volt: f64,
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
        for (held, index) in self.held.iter_mut().zip([
            FILTER_CUTOFF,
            RESONANCE,
            FILTER_ENVELOPE_DEPTH,
            HIGHPASS_CUTOFF,
            KEYBOARD_TRACKING,
            VCF_CALIBRATION,
            VCF_SPREAD,
            FILTER_LFO_DEPTH,
        ]) {
            let change = match (self.initialized, index) {
                (false, _) => 1.,
                (_, HIGHPASS_CUTOFF) if parameters[CONTROL_PATH] != 0. => {
                    coefficients.scanned_highpass_change
                }
                (_, HIGHPASS_CUTOFF) => coefficients.highpass_change,
                _ => coefficients.panel_change,
            };
            let target = f64::from(parameters[index]);
            *held += change * (target - *held);
            // Reach exact bypass and avoid lingering denormals after automation.
            if (target - *held).abs() < 1e-12 {
                *held = target;
            }
        }
        self.initialized = true;
        let [
            cutoff,
            resonance,
            envelope,
            highpass,
            tracking,
            early,
            spread,
            lfo_depth,
        ] = self.held;
        // Service adjustments 14 and 16 set independent spans and anchors.
        // Slew the change in log frequency without clearing the capacitors.
        let blend = |late: f64, first: f64| late + early * (first - late);
        let panel_octaves = blend(
            (cutoff - 0.4) * 500_f64.log2(),
            (cutoff - 0.5) * 200_f64.log2(),
        );
        // Simulation fits to the TP6 drawings, adjustments 17 and 23.
        let resonance_limit = blend(MAXIMUM_RESONANCE, 3.50);
        let modulation_octaves = blend(2.49, 2.93) * lfo_depth * f64::from(lfo);
        FilterFrame {
            highpass_hz: if parameters[CONTROL_PATH] != 0. {
                interpolate(highpass, BIAS.len(), |i| BIAS[i][1])
                    / (TAU * HIGH_PASS_SCALE * HIGH_PASS_FARADS)
            } else {
                highpass_corner(highpass)
            },
            highpass_position: highpass,
            resonance_position: resonance,
            resonance: feedback_fraction(resonance),
            spread,
            voice: 0,
            tap_index: parameters[FILTER_SLOPE] as usize,
            resonance_limit,
            panel_octaves,
            octaves_per_volt: blend(500_f64.log2(), 200_f64.log2()) / 5.,
            modulation_octaves,
            tracking,
            envelope_depth: 6. * envelope,
        }
    }
}

impl FilterFrame {
    // Pad (AL-6) and bender bypass the programmable IC15 depth.
    pub(crate) fn with_performance_voltage(mut self, volts: f64) -> Self {
        self.panel_octaves += volts * self.octaves_per_volt;
        self
    }

    pub fn for_voice(mut self, index: usize, profile: &FilterCalibration) -> Self {
        self = self.with_calibration(profile);
        self.voice = index;
        if self.spread != 0. {
            let variation = &super::variation::VOICES[index];
            self.panel_octaves *= 1. + self.spread * variation.width;
            self.panel_octaves += self.spread * variation.tune_cents / 1200.;
            self.tracking *= 1. + self.spread * variation.tracking;
            self.highpass_hz *= 1. + self.spread * variation.highpass;
            self.resonance *= 1. + self.spread * variation.feedback;
        }
        self
    }

    pub fn with_calibration(mut self, profile: &FilterCalibration) -> Self {
        if let Some(curves) = &profile.control_curves {
            self.highpass_hz = interpolate(self.highpass_position, curves.highpass_hz.len(), |i| {
                curves.highpass_hz[i]
            });
            self.resonance = interpolate(
                self.resonance_position,
                curves.feedback_fraction.len(),
                |i| curves.feedback_fraction[i],
            );
        }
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
