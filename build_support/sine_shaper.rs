//! Static TR10A/TR11A and IC13A pin 3 network, JP-8 module sheet.
//! Equal opposing Vbe drops, no base current and ideal saturation.
use std::fmt::Write;

const COLLECTOR_CONDUCTANCE: f64 = 1. / 15e3 + 1. / 39e3 + 1. / 120e3;
const HALF_SEGMENTS: usize = 1024;

fn solve_voltage(mut lower: f64, mut upper: f64, balance: impl Fn(f64) -> f64) -> f64 {
    for _ in 0..56 {
        let voltage = (lower + upper) / 2.;
        if balance(voltage) > 0. {
            lower = voltage;
        } else {
            upper = voltage;
        }
    }
    (lower + upper) / 2.
}

fn active_collector(ramp: f64, junction: f64) -> f64 {
    (15. / 15e3 - ramp / 10e3 + junction / 120e3) / COLLECTOR_CONDUCTANCE
}

fn junction_volts(ramp: f64) -> f64 {
    // ROHM Fig. 2 at 25 °C, about 535 mV at 0.2 mA and 615 mV at 1 mA.
    // Extrapolation below that range remains a source of uncertainty.
    let slope_volts = 0.080 / 5_f64.ln();
    let saturation_amperes = 0.2e-3 * (-0.535 / slope_volts).exp();
    solve_voltage(-1., 1., |junction| {
        let collector = active_collector(ramp, junction).max(ramp);
        let pair_current = 2. * saturation_amperes * (junction / slope_volts).sinh();
        (collector - junction) / 120e3 + (-15. - junction) / 240e3 - junction / 47e3 - pair_current
    })
}

pub fn write_transfer(source: &mut String) {
    // Put a knot exactly where TR11A enters saturation. This avoids
    // smearing the fold or requiring a large uniform table.
    let crossover = solve_voltage(0., 10., |ramp| {
        active_collector(ramp, junction_volts(ramp)) - ramp
    }) / 10.;
    writeln!(source, "pub const FOLD_PHASE: f64 = {crossover:?};").unwrap();
    writeln!(
        source,
        "pub static SHAPER: [(f64,f64);{}]=[",
        2 * HALF_SEGMENTS + 1
    )
    .unwrap();
    let mut integral = 0.;
    let mut previous = 0.;
    for index in 0..=2 * HALF_SEGMENTS {
        let fraction = index as f64 / HALF_SEGMENTS as f64;
        let (phase, span) = if index <= HALF_SEGMENTS {
            (fraction * crossover, crossover)
        } else {
            (
                crossover + (fraction - 1.) * (1. - crossover),
                1. - crossover,
            )
        };
        let voltage = junction_volts(10. * phase);
        if index > 0 {
            integral += (previous + voltage) * 0.5 * span / HALF_SEGMENTS as f64;
        }
        writeln!(source, "({voltage:?},{integral:?}),").unwrap();
        previous = voltage;
    }
    source.push_str("];\n");
}
