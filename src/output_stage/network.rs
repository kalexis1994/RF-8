//! Panel board B and level-select board, service notes sheet 19.
//! In Whole mode TR4 and TR5 connect both gangs to the same source.
use crate::parameters::*;

fn parallel(first: f64, second: f64) -> f64 {
    first * second / (first + second)
}

#[derive(Clone, Copy)]
pub(super) struct Volume {
    pub top: f64,
    pub wiper: f64,
}

impl Volume {
    pub fn new(travel: f64) -> Self {
        // Each wiper drives the part inverter and one input of IC2.
        let bottom = parallel(50e3 * travel, 68e3 / 2.);
        let track = 50e3 * (1. - travel) + bottom;
        // R34/R35 feed the phones summer before VR1. Both gangs are loaded.
        let load = parallel(track, 68e3) / 2.;
        let top = load / (load + 15e3 / 2.);
        Self {
            top,
            wiper: top * bottom / track,
        }
    }
}

pub(super) fn line_divider(load: f64, padded: bool) -> f64 {
    // R7–R9 feed the permanently connected 8.2 kΩ / 1 kΩ ladders.
    // Only the external termination moves when the switch changes.
    if padded {
        let shunt = parallel(1e3, load);
        shunt / (1e3 + 8.2e3 + shunt)
    } else {
        let shunt = parallel(9.2e3, load);
        shunt / (1e3 + shunt)
    }
}

pub(super) struct Phones {
    pub divider: f64,
    pub swing: f64,
}

impl Phones {
    pub fn new(ear_ohms: f64, level: usize) -> Self {
        // R1, then R12, R11 or bypass, followed by two R9/R10 branches.
        let common = 47. + [220., 47., 0.][level];
        let load = common + (47. + ear_ohms) / 2.;
        Self {
            divider: ear_ohms / (2. * load),
            swing: (70e-3 * load).min(13.5),
        }
    }
}

pub(super) struct Loads {
    pub volume: Volume,
    pub line: f64,
    pub phones: Phones,
    pub xlr_divider: f64,
    pub xlr_seconds: f64,
}

impl Loads {
    pub fn new(settings: &Parameters) -> Self {
        let differential = f64::from(settings[XLR_LOAD_OHMS]);
        let series = differential + 2. * 330.;
        Self {
            volume: Volume::new(f64::from(settings[OUTPUT_LEVEL])),
            line: line_divider(
                1e3 * f64::from(settings[LINE_LOAD_KOHMS]),
                settings[LINE_PAD] > 0.5,
            ),
            phones: Phones::new(
                f64::from(settings[PHONES_LOAD_OHMS]),
                settings[PHONES_LEVEL] as usize,
            ),
            xlr_divider: differential / series,
            // Two equal 47 µF nonpolar capacitors in series with the receiver.
            xlr_seconds: series * 47e-6 / 2.,
        }
    }
}
