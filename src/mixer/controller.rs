//! IC18, R100/C15 and both halves of IC2 on the module controller.
use super::calibration::BiasPath;
use crate::parameters::*;

include!(concat!(env!("OUT_DIR"), "/mixer_control.rs"));

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Revision {
    Revised,
    Early,
    GroundedR21,
}

pub(crate) fn early_noise_boards(parameters: &Parameters) -> [bool; 2] {
    let upper = parameters[NOISE_BOARD] > 0.5;
    let lower = match parameters[LOWER_NOISE_BOARD] as u8 {
        1 => false,
        2 => true,
        _ => upper,
    };
    [upper, lower]
}

impl Revision {
    pub(super) fn pair(parameters: &Parameters) -> [Self; 2] {
        match parameters[MIXER_BOARD] as u8 {
            1 => [Self::Early; 2],
            2 => {
                let boards = early_noise_boards(parameters);
                boards.map(|early| match (early, boards[0] != boards[1]) {
                    (false, _) => Self::Revised,
                    (true, false) => Self::Early,
                    (true, true) => Self::GroundedR21,
                })
            }
            _ => [Self::Revised; 2],
        }
    }

    fn levels(self, volts: f64) -> [f64; 2] {
        let table = &LEVELS[self as usize];
        let position = (volts * 100. + 5.).clamp(0., 512.);
        let left = (position as usize).min(511);
        let fraction = position - left as f64;
        std::array::from_fn(|i| table[left][i] + fraction * (table[left + 1][i] - table[left][i]))
    }
}

pub(super) fn emitter_drive(volts: f64) -> f64 {
    let position = (volts * 100.).clamp(0., 600.);
    let left = (position as usize).min(599);
    DRIVE[left] + (position - left as f64) * (DRIVE[left + 1] - DRIVE[left])
}

pub(super) struct Command {
    revision: Revision,
    target: f64,
    step: f64,
    paths: [BiasPath; 2],
    settled: Levels,
}

impl Command {
    pub(super) fn new(revision: Revision, position: f64, sample_rate_hz: f64) -> Self {
        let [start, end, rate] = C15[revision as usize];
        let maximum = [revision.levels(start)[0], revision.levels(end)[1]];
        let target = start + (end - start) * position;
        let paths = std::array::from_fn(|i| BiasPath::service(maximum[i], i));
        Self {
            revision,
            target,
            step: -(-rate / sample_rate_hz).exp_m1(),
            paths,
            settled: Levels::new(revision.levels(target), paths),
        }
    }
}

#[derive(Default)]
pub(crate) struct Controller {
    capacitor: Option<f64>,
}

#[derive(Clone, Copy)]
pub(crate) struct Levels {
    pub(super) volts: [f64; 2],
    pub(super) nominal_amps: [f64; 2],
}

impl Levels {
    // All four untrimmed voices on this controller share the same currents.
    fn new(volts: [f64; 2], paths: [BiasPath; 2]) -> Self {
        Self {
            volts,
            nominal_amps: std::array::from_fn(|i| paths[i].amps(volts[i])),
        }
    }
}

impl Controller {
    pub(super) fn advance(&mut self, command: &Command) -> Levels {
        let previous = self.capacitor.get_or_insert(command.target);
        if (command.target - *previous).abs() < 1e-12 {
            *previous = command.target;
            return command.settled;
        }
        let delta = command.step * (command.target - *previous);
        let midpoint = *previous + 0.5 * delta;
        *previous += delta;
        Levels::new(command.revision.levels(midpoint), command.paths)
    }
}

#[cfg(test)]
#[path = "../../build_support/switching_diode.rs"]
mod diode;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loaded_c15_reaches_the_expected_voltage_at_equal_wall_time() {
        for (board, tau) in [
            (
                Revision::Revised,
                10e-6 / (1. / 1e3 + 1. / 39e3 + 1. / 377e3),
            ),
            (
                Revision::Early,
                10e-6 / (1. / 1e3 + 1. / 47e3 + 1. / 1010e3),
            ),
        ] {
            for rate in [8000, 44100, 48000, 96000, 384000] {
                let start = Command::new(board, 0., f64::from(rate));
                let end = Command::new(board, 1., f64::from(rate));
                let mut controller = Controller::default();
                controller.advance(&start);
                for _ in 0..rate / 100 {
                    controller.advance(&end);
                }
                let position =
                    (controller.capacitor.unwrap() - start.target) / (end.target - start.target);
                assert!((position - (1. - (-0.01_f64 / tau).exp())).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn off_grid_level_voltages_balance_diode_and_feedback_currents() {
        let mut worst: f64 = 0.;
        for step in 0..1000 {
            let cap = 4.86 * (f64::from(step) + 0.5) / 1000.;
            let [first, second] = Revision::Revised.levels(cap);
            let plus = cap * 47. / 377.;
            for (out, input, feedback, resistor, pull, requested) in [
                (first, 0., 56e3, 27e3, 150e3, 15. / 120e3 - cap / 39e3),
                (second, plus, 120e3, 39e3, 220e3, plus / 12e3),
            ] {
                let current = requested - (out - input) / feedback;
                let anode = (out / resistor - 15. / pull - current) / (1. / resistor + 1. / pull);
                let error = current - diode::current_amps(anode - input);
                worst = worst.max(error.abs());
            }
        }
        println!(
            "IC2 maximum off-grid diode current residual {:.4} nA",
            worst * 1e9
        );
        assert!(worst < 50e-9);
    }
}
