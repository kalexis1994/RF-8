//! Solve the forward diode drop at a specified series resistance.
use crate::switching_diode::current_amps;

fn drops(resistance: f64) -> [f64; 1025] {
    std::array::from_fn(|index| {
        let drive = index as f64 / 64.;
        let (mut low, mut high) = (0., drive.min(1.5));
        for _ in 0..48 {
            let drop = (low + high) * 0.5;
            if drop + current_amps(drop) * resistance > drive {
                high = drop;
            } else {
                low = drop;
            }
        }
        high
    })
}

pub fn tables() -> String {
    let detector = drops(39e3);
    let protection = drops(1e3);
    format!(
        "static DETECTOR: [f64;1025] = {detector:?};\nstatic PROTECTION: [f64;1025] = {protection:?};"
    )
}
