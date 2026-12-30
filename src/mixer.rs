//! Module sheet 12. IC8 and IC15 sum currents into IC24 before the HPF.
mod calibration;
mod controller;
mod input;
#[cfg(test)]
mod input_tests;
mod output;
#[cfg(test)]
mod output_tests;
#[cfg(test)]
mod processor_tests;
#[cfg(test)]
mod tests;

use crate::{
    oscillator::{SUBSTEPS, SelectorSample},
    parameters::*,
};
pub use calibration::MixerCalibration;
use controller::{Command, Revision};
pub(crate) use controller::{Controller, Levels, early_noise_boards};

const FEEDBACK_OHMS: f64 = 100e3;
pub(crate) use input::NOISE_BUS_OHMS;
use input::{Port, Transfer};

pub(crate) struct Coefficients {
    commands: [Command; 2],
    ports: [Port; 2],
    nominal: [Transfer; 2],
    feedback: output::OutputStage,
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
            feedback: output::OutputStage::new(seconds),
        }
    }

    pub fn advance_board(&self, controller: &mut Controller, board: usize) -> Levels {
        controller.advance(&self.commands[board])
    }

    #[cfg(test)]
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
        rates.feedback.advance(&mut self.feedback_volts, target)
    }

    fn paths(&self, levels: Levels, rates: &Coefficients) -> ([f64; 2], [Transfer; 2]) {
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
        (gains, transfers)
    }

    pub fn initialize_bias(
        &mut self,
        levels: Levels,
        rates: &Coefficients,
        parameters: &Parameters,
        lfo: f32,
    ) -> f64 {
        let (gains, transfers) = self.paths(levels, rates);
        let duty = crate::oscillator::pulse_duty(parameters, 0., lfo);
        let mut mean = 0.;
        for (index, waveform) in [OSCILLATOR_ONE_WAVEFORM, OSCILLATOR_TWO_WAVEFORM]
            .into_iter()
            .enumerate()
        {
            let width = if parameters[waveform] == 2. {
                duty
            } else {
                0.5
            };
            mean += gains[index] * transfers[index].cycle_mean(index, width);
        }
        self.feedback_volts = mean.clamp(-output::SWING, output::SWING);
        self.feedback_volts
    }

    pub fn tp4_volts(
        &mut self,
        input: [SelectorSample; SUBSTEPS],
        levels: Levels,
        rates: &Coefficients,
    ) -> [f64; SUBSTEPS] {
        let (gains, transfers) = self.paths(levels, rates);
        input.map(|sample| {
            let target = gains[0] * transfers[0].current_fraction(&sample, 0)
                + gains[1] * transfers[1].current_fraction(&sample, 1);
            self.sum(target, rates)
        })
    }
}
