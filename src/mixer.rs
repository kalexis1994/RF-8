//! Module sheet 12. IC8 and IC15 sum currents into IC24 before the HPF.
mod calibration;
mod controller;
#[cfg(test)]
mod processor_tests;
#[cfg(test)]
mod tests;

use crate::{
    bipolar::{THERMAL_PAIR_VOLTS, pair_current},
    oscillator::SUBSTEPS,
    parameters::*,
};
pub use calibration::MixerCalibration;
use controller::{Command, Revision};
pub(crate) use controller::{Controller, Levels, early_noise_boards};

const FEEDBACK_OHMS: f64 = 100e3;
const LEVEL_INPUT: f64 = 100e3 + 470.;
// R102/R104 load the same IC14 output independently of X-MOD depth.
const SECOND_INPUT: f64 = 1. / (1. / LEVEL_INPUT + 1. / (100e3 + 330.));
pub(crate) const NOISE_BUS_OHMS: f64 = SECOND_INPUT / 4.;

#[derive(Clone, Copy)]
struct Port {
    divider: f64,
    pulse: bool,
}

impl Port {
    fn new(channel: usize, source_ohms: f64, pulse: bool) -> Self {
        let load = [LEVEL_INPUT, SECOND_INPUT][channel];
        Self {
            divider: 470. / LEVEL_INPUT * load / (load + source_ohms),
            pulse,
        }
    }

    fn pulse(channel: usize) -> Self {
        // Conducting comparator, 4.7 kΩ series and 10 kΩ pull-down.
        Self::new(channel, 4700. * 10000. / 14700., true)
    }

    fn select(channel: usize, waveform: u8) -> Self {
        match (channel, waveform) {
            (1, 3) => Self::new(channel, 0., false), // R7 is on the shared noise board.
            (_, 2 | 3) => Self::pulse(channel),
            _ => Self::new(channel, 10e3, false),
        }
    }

    fn fraction(self, volts: f64) -> f64 {
        pair_current(self.divider * volts / THERMAL_PAIR_VOLTS)
    }

    fn transfer(self, offset: f64) -> Transfer {
        if self.pulse {
            // Integrate high and low currents separately at fractional edges.
            let low = pair_current(offset / THERMAL_PAIR_VOLTS);
            let high = pair_current((10. * self.divider + offset) / THERMAL_PAIR_VOLTS);
            Transfer::Pulse {
                low,
                delta: (high - low) / 10.,
            }
        } else {
            Transfer::Continuous {
                divider: self.divider,
                offset,
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Transfer {
    Pulse { low: f64, delta: f64 },
    Continuous { divider: f64, offset: f64 },
}

impl Transfer {
    fn current_fraction(&self, volts: f64) -> f64 {
        match *self {
            Self::Pulse { low, delta } => low + delta * volts,
            Self::Continuous { divider, offset } => {
                pair_current((divider * volts + offset) / THERMAL_PAIR_VOLTS)
            }
        }
    }
}

pub(crate) struct Coefficients {
    commands: [Command; 2],
    ports: [Port; 2],
    nominal: [Transfer; 2],
    feedback: crate::rc_feedback::RcFeedback,
}

impl Coefficients {
    pub fn new(parameters: &Parameters, sample_rate_hz: f32) -> Self {
        let rate = f64::from(sample_rate_hz);
        let seconds = 1. / (rate * SUBSTEPS as f64);
        let ports = [
            Port::select(0, parameters[OSCILLATOR_ONE_WAVEFORM] as u8),
            Port::select(1, parameters[OSCILLATOR_TWO_WAVEFORM] as u8),
        ];
        Self {
            commands: Revision::pair(parameters).map(|revision| {
                Command::new(revision, f64::from(parameters[OSCILLATOR_MIX]), rate)
            }),
            ports,
            nominal: ports.map(|port| port.transfer(0.)),
            feedback: crate::rc_feedback::RcFeedback::new(seconds, FEEDBACK_OHMS, 10e-12),
        }
    }

    pub fn advance(&self, controllers: &mut [Controller; 2]) -> [Levels; 2] {
        std::array::from_fn(|i| controllers[i].advance(&self.commands[i]))
    }
}

#[derive(Default, Clone, Copy)]
pub(crate) struct SourceMixer {
    pub calibration: MixerCalibration,
    feedback_volts: f64,
}

impl SourceMixer {
    fn sum(&mut self, target: f64, rates: &Coefficients) -> f64 {
        // The inverting OTA inputs and IC24 give positive overall gain.
        // Exact mean and final capacitor voltage for a held current.
        let target = target.clamp(-13.5, 13.5);
        rates.feedback.advance(&mut self.feedback_volts, target)
    }

    pub fn tp4_volts(
        &mut self,
        input: [[f64; 2]; SUBSTEPS],
        levels: Levels,
        rates: &Coefficients,
    ) -> [f64; SUBSTEPS] {
        let currents = match self.calibration.paths {
            None => levels.nominal_amps,
            Some(paths) => std::array::from_fn(|i| paths[i].amps(levels.volts[i])),
        };
        let gains = currents.map(|amps| amps * FEEDBACK_OHMS);
        let mut transfers = rates.nominal;
        for (i, offset) in self.calibration.offsets.into_iter().enumerate() {
            if offset != 0. {
                transfers[i] = rates.ports[i].transfer(offset);
            }
        }
        input.map(|[first, second]| {
            let target = gains[0] * transfers[0].current_fraction(first)
                + gains[1] * transfers[1].current_fraction(second);
            self.sum(target, rates)
        })
    }
}
