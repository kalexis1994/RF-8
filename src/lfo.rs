//! JP-8 Whole mode. Panel A selects one send for both module controllers.
mod calibration;
#[cfg(test)]
mod capture_tests;
#[cfg(test)]
mod measurements;
mod oscillator;
mod pad;
#[cfg(test)]
mod pad_tests;
#[cfg(test)]
mod processor_tests;
#[cfg(test)]
mod service_test;
#[cfg(test)]
mod transient_tests;
use crate::{
    bipolar::{THERMAL_PAIR_VOLTS, pair_current},
    parameters::*,
};
pub use calibration::LfoCalibration;
use oscillator::Oscillator;

include!(concat!(env!("OUT_DIR"), "/lfo_tables.rs"));

const SEND_TAU: f64 = 100e3 * 1e-9;
fn lookup(table: &[f64; 1025], address: f64) -> f64 {
    let address = address.clamp(0., 1024.);
    let left = (address as usize).min(1023);
    table[left] + (table[left + 1] - table[left]) * (address - left as f64)
}

pub(crate) struct Rates {
    seconds: f64,
    send_step: f64,
    frequency_step: f64,
    delay_step: f64,
    depth_step: f64,
    pitch_step: f64,
    log_bias_amps: f64,
    steady_current: f64,
    delay_seconds: f64,
    pad: pad::PadRates,
}

impl Rates {
    pub fn new(parameters: &Parameters, sample_rate_hz: f32) -> Self {
        let seconds = 1. / f64::from(sample_rate_hz);
        let bias_amps = f64::from(parameters[LFO_RATE_HZ]) * oscillator::bias_per_hz();
        let pole = |tau: f64| -(-seconds / tau).exp_m1();
        Self {
            seconds,
            send_step: pole(SEND_TAU),
            // The converter inputs shunt the two sample-and-hold capacitors.
            // VR3 and VR8 are assumed centered for small-signal loading.
            frequency_step: pole(0.47e-6 / (1. / 15e3 + 1. / 560. + 1. / 27e3 + 1. / 245e3)),
            delay_step: pole(0.47e-6 / (1. / 11e3 + 1. / 560. + 1. / 495e3)),
            pad: pad::PadRates::new(parameters, seconds),
            depth_step: pole(1e3 * 10e-6),
            pitch_step: pole(10e3 * 1e-6),
            log_bias_amps: bias_amps.ln(),
            steady_current: oscillator::charging_current(bias_amps),
            delay_seconds: f64::from(parameters[LFO_DELAY_SECONDS]),
        }
    }
}

use crate::controller_noise::CaptureSignal;

struct Controls<'a> {
    waveform: u8,
    trim: LfoCalibration,
    noise: &'a CaptureSignal,
}

#[derive(Default)]
pub(crate) struct Controller {
    pub calibration: LfoCalibration,
    core: Oscillator,
    pad: pad::Pad,
    pub pad_pressed: bool,
    log_bias_amps: Option<f64>,
    delay_seconds: Option<f64>,
    progress: Option<f64>,
    vibrato: Option<f64>,
    pwm_depth: Option<f64>,
}

pub(crate) struct Frame {
    pub shared: f32,
    pub pad: pad::Output,
    pub filter: f32,
    pub pulse_width: f32,
    pub vibrato_octaves: f32,
}

fn settle(memory: &mut Option<f64>, target: f64, step: f64) -> f64 {
    let value = memory.get_or_insert(target);
    *value += (target - *value) * step;
    if (target - *value).abs() < 1e-12 {
        *value = target;
    }
    *value
}

// Normalize the BA662 differential transfer at the reference input swing.
fn ota(input: f64, divider: f64) -> f64 {
    let scale = 5. * divider / THERMAL_PAIR_VOLTS;
    pair_current(input * scale) / pair_current(scale)
}

impl Controller {
    pub fn trigger_delay(&mut self) {
        self.progress = Some(0.);
    }

    fn delay_gain(&mut self, rates: &Rates) -> f64 {
        let delay = settle(
            &mut self.delay_seconds,
            rates.delay_seconds,
            rates.delay_step,
        );
        let Some(progress) = self.progress.as_mut() else {
            return 1.;
        };
        if delay <= rates.seconds {
            self.progress = None;
            return 1.;
        }
        *progress += rates.seconds / (delay * self.calibration.delay_scale);
        let gain = lookup(&DELAY_GAIN, *progress * 512.);
        if *progress >= 2. {
            self.progress = None;
        }
        gain
    }

    #[cfg(test)]
    pub fn advance(
        &mut self,
        parameters: &Parameters,
        rates: &Rates,
        noise_volts: f64,
        wheel: f32,
    ) -> Frame {
        self.advance_with_noise(
            parameters,
            rates,
            &CaptureSignal::constant(noise_volts),
            wheel,
        )
    }

    pub fn advance_with_noise(
        &mut self,
        parameters: &Parameters,
        rates: &Rates,
        noise: &CaptureSignal,
        wheel: f32,
    ) -> Frame {
        let log_bias = settle(
            &mut self.log_bias_amps,
            rates.log_bias_amps,
            rates.frequency_step,
        );
        let current = if log_bias == rates.log_bias_amps {
            rates.steady_current
        } else {
            oscillator::charging_current(log_bias.exp())
        };
        let speed = current * self.calibration.speed / self.calibration.timing_farads;
        let controls = Controls {
            waveform: parameters[LFO_SHAPE] as u8,
            trim: self.calibration,
            noise,
        };
        let send = self.core.advance(rates, speed, &controls);
        // IC16 and R136/R138 feed LM-26 and the three downstream OTA paths.
        let shared = self.delay_gain(rates) * ota(send / 5., 470. / 68470.);
        let pitch = settle(
            &mut self.vibrato,
            f64::from(parameters[VIBRATO_DEPTH]),
            rates.pitch_step,
        );
        let pwm = settle(
            &mut self.pwm_depth,
            f64::from(parameters[PULSE_WIDTH_MODULATION]),
            rates.depth_step,
        );
        // IC14 and IC15 have the same input divider on the revised board.
        let frequency_modulation = ota(shared, 1. / 271.);
        let vibrato = frequency_modulation * (pitch + f64::from(wheel)) / 12.;
        Frame {
            shared: shared as f32,
            pad: self.pad.advance(
                &rates.pad,
                self.pad_pressed || parameters[PAD_PRESS] > 0.5 || parameters[PAD_HOLD] > 0.5,
                send,
            ),
            filter: frequency_modulation as f32,
            pulse_width: (pwm * shared) as f32,
            vibrato_octaves: vibrato as f32,
        }
    }
}
