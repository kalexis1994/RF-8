//! Solve IC2 and the grounded-base level transistors outside the audio callback.
use crate::{emitter::emitter_current, switching_diode::current_amps};

struct Feedback {
    direct: f64,
    series: f64,
    pull_down: f64,
}

impl Feedback {
    // The anode returns to -15 V through R14 or R26. The cathode sees
    // the virtual input, which is above ground on the second amplifier.
    fn output(&self, virtual_input: f64, open_diode_output: f64) -> f64 {
        let (mut low, mut high) = (-16., 1.);
        for _ in 0..52 {
            let drop = (low + high) * 0.5;
            let anode = virtual_input + drop;
            let diode = current_amps(drop);
            let output = open_diode_output - self.direct * diode;
            let available = (output - anode) / self.series - (anode + 15.) / self.pull_down;
            if available > diode {
                low = drop;
            } else {
                high = drop;
            }
        }
        open_diode_output - self.direct * current_amps(high)
    }
}

struct Board {
    first: Feedback,
    second: Feedback,
    r18: f64,
    r19: f64,
    r20: f64,
    r21: f64,
    r24: f64,
    return_volts: f64,
}

impl Board {
    fn early(return_volts: f64) -> Self {
        Self {
            first: Feedback {
                direct: 68e3,
                series: 22e3,
                pull_down: 100e3,
            },
            second: Feedback {
                direct: 22e3,
                series: 100.,
                pull_down: 100e3,
            },
            r18: 150e3,
            r19: 47e3,
            r20: 10e3,
            r21: 1e6,
            r24: 47e3,
            return_volts,
        }
    }

    fn revised() -> Self {
        Self {
            first: Feedback {
                direct: 56e3,
                series: 27e3,
                pull_down: 150e3,
            },
            second: Feedback {
                direct: 120e3,
                series: 39e3,
                pull_down: 220e3,
            },
            r18: 120e3,
            r19: 39e3,
            r20: 330e3,
            r21: 47e3,
            r24: 12e3,
            return_volts: 0.,
        }
    }

    fn load_siemens(&self) -> f64 {
        1. / 1e3 + 1. / self.r19 + 1. / (self.r20 + self.r21)
    }

    fn capacitor_volts(&self, command: f64) -> f64 {
        (command / 1e3 + self.return_volts / (self.r20 + self.r21)) / self.load_siemens()
    }

    fn levels(&self, capacitor: f64) -> [f64; 2] {
        let first = self.first.direct * (15. / self.r18 - capacitor / self.r19);
        let input = (capacitor * self.r21 + self.return_volts * self.r20) / (self.r20 + self.r21);
        let second = input * (1. + self.second.direct / self.r24);
        [
            self.first.output(0., first),
            self.second.output(input, second),
        ]
    }
}

pub fn tables() -> String {
    let boards = [Board::revised(), Board::early(-15.), Board::early(0.)];
    let filters = boards.each_ref().map(|b| {
        [
            b.capacitor_volts(0.),
            b.capacitor_volts(5.),
            b.load_siemens() / 10e-6,
        ]
    });
    // Share the same C15 voltage axis across revisions for live switching.
    let levels: [[[f64; 2]; 513]; 3] =
        boards.map(|board| std::array::from_fn(|i| board.levels(i as f64 * 0.01 - 0.05)));
    // Tabulate R * I. Translate the argument for each VR13/VR15 resistance.
    let drive: [f64; 601] = std::array::from_fn(|i| {
        let command = i as f64 * 0.01;
        27e3 * emitter_current(|drop| (command - drop) / 27e3)
    });
    format!(
        "const C15: [[f64;3];3] = {filters:?};\nstatic LEVELS: [[[f64;2];513];3] = {levels:?};\nstatic DRIVE: [f64;601] = {drive:?};"
    )
}
