//! JP-8 jack board, from the two IC1 sums to loaded connectors.
mod driver;
#[cfg(test)]
mod frequency_tests;
mod network;
#[cfg(test)]
mod processor_tests;
mod residual;
#[cfg(test)]
mod residual_tests;
#[cfg(test)]
mod tests;

use crate::{
    oscillator::{Decimator, SUBSTEPS},
    parameters::*,
};
use driver::{Pole, Response, Summer};
use network::{Loads, Volume, line_divider};

#[derive(Clone, Copy)]
enum Jack {
    Mix,
    Line,
    Balanced,
    Phones,
}

pub(crate) struct Circuit {
    jack: Jack,
    loads: Loads,
    parts: Option<[Volume; 2]>,
    summer_step: f64,
    driver_step: f64,
    line_feedback: Pole,
    phones_feedback: Pole,
    inverter: Pole,
    coupling: Pole,
    residual: Option<residual::Reference>,
    monitor_gain: f32,
}

impl Circuit {
    pub fn new(settings: &Parameters, rate: f32) -> Self {
        let seconds = 1. / (f64::from(rate) * SUBSTEPS as f64);
        let loads = Loads::new(settings);
        let jack = match settings[OUTPUT_JACK] as u8 {
            1 => Jack::Line,
            2 => Jack::Balanced,
            3 => Jack::Phones,
            _ => Jack::Mix,
        };
        // One 3 Vpp TP6 source at full VR1 into the reference Mix receiver
        // keeps the previous small-signal peak of 0.32 before host limiting.
        let reference = 1.5 * 47. / 68. * Volume::new(1.).wiper * line_divider(10e3, false);
        let mut monitor_gain = (0.32 / reference) as f32;
        if matches!(jack, Jack::Phones) || settings[OUTPUT_LEVEL] == 0. {
            // Phones are tapped before VR1. Preserve the plugin volume control.
            monitor_gain *= settings[OUTPUT_LEVEL];
        }
        Self {
            jack,
            parts: network::balance(settings),
            summer_step: seconds * 1e6,
            driver_step: seconds * 3e6,
            line_feedback: Pole::new(seconds, 68e3 * 22e-12),
            phones_feedback: Pole::new(seconds, 47e3 * 22e-12),
            // Unity inverter, noise gain two, 8 MHz gain-bandwidth proxy.
            inverter: Pole::new(seconds, 2. / (std::f64::consts::TAU * 8e6)),
            coupling: Pole::new(seconds, loads.xlr_seconds),
            residual: (settings[OUTPUT_NOISE] > 0.5)
                .then(|| residual::Reference::new(&loads, rate)),
            loads,
            monitor_gain,
        }
    }
}

#[derive(Default)]
pub(crate) struct Board {
    buses: [Summer; 2],
    mix: Response,
    lines: [PartDriver; 2],
    phones: Response,
    residual: residual::Noise,
    histories: [Decimator; 6],
}

#[derive(Default)]
struct PartDriver {
    line: Response,
    reverse: Response,
    balanced: Response,
}

impl PartDriver {
    fn drive(&mut self, wiper: f64, circuit: &Circuit) -> [f64; 2] {
        let step = circuit.driver_step;
        let line = self.line.drive(-wiper, &circuit.line_feedback, step, 13.5);
        let reverse = self.reverse.drive(-line, &circuit.inverter, step, 13.5);
        let balanced = self.balanced.coupled(line - reverse, &circuit.coupling);
        [
            line * circuit.loads.line,
            balanced * circuit.loads.xlr_divider,
        ]
    }
}

impl Board {
    #[cfg(test)]
    fn connector_volts(&mut self, buses: [f64; 2], circuit: &Circuit) -> [f64; 4] {
        let [mix, line, xlr, phones, ..] = self.outputs(buses, circuit);
        [mix, line, xlr, phones]
    }

    fn outputs(&mut self, buses: [f64; 2], circuit: &Circuit) -> [f64; 6] {
        let loads = &circuit.loads;
        let step = circuit.driver_step;
        let upper = self.buses[0].advance(buses[0], circuit.summer_step);
        let lower = self.buses[1].advance(buses[1], circuit.summer_step);
        let (wipers, phones_input) = if let Some([u, l]) = circuit.parts {
            (
                [upper * u.wiper, lower * l.wiper],
                -(47. / 68.) * (upper * u.top + lower * l.top),
            )
        } else {
            let common = 0.5 * (upper + lower);
            (
                [common * loads.volume.wiper; 2],
                -2. * (47. / 68.) * common * loads.volume.top,
            )
        };
        let mix = self
            .mix
            .drive(-(wipers[0] + wipers[1]), &circuit.line_feedback, step, 13.5);
        let [line, xlr] = self.lines[0].drive(wipers[0], circuit);
        let [lower_line, lower_xlr] = if circuit.parts.is_some() {
            self.lines[1].drive(wipers[1], circuit)
        } else {
            [line, xlr]
        };
        let phones = self.phones.drive(
            phones_input,
            &circuit.phones_feedback,
            step,
            loads.phones.swing,
        );
        [
            mix * loads.line,
            line,
            xlr,
            phones * loads.phones.divider,
            lower_line,
            lower_xlr,
        ]
    }

    #[cfg(test)]
    pub fn render(&mut self, buses: [[f64; SUBSTEPS]; 2], circuit: &Circuit) -> f32 {
        self.render_stereo(buses, circuit)[0]
    }

    pub fn render_stereo(
        &mut self,
        [upper, lower]: [[f64; SUBSTEPS]; 2],
        circuit: &Circuit,
    ) -> [f32; 2] {
        for (a, b) in upper.into_iter().zip(lower) {
            let volts = self.outputs([a, b], circuit);
            let count = if circuit.parts.is_some() { 6 } else { 4 };
            for (history, voltage) in self.histories[..count].iter_mut().zip(volts) {
                history.push(voltage as f32);
            }
        }
        let residual = self
            .residual
            .sample(circuit.jack, circuit.residual.as_ref());
        let monitor = |index: usize| {
            let signal = (self.histories[index].output() + residual) * circuit.monitor_gain;
            signal / (1. + signal * signal).sqrt()
        };
        let upper = monitor(circuit.jack as usize);
        let lower = match (circuit.parts, circuit.jack) {
            (Some(_), Jack::Line) => monitor(4),
            (Some(_), Jack::Balanced) => monitor(5),
            _ => upper,
        };
        [lower, upper]
    }
}
