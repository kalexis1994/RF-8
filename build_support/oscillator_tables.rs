use std::{f64::consts::TAU, fmt::Write};

/// IC13A pin 3. Solve the antiparallel D9A/D10A network at build time.
/// Assumed diode pair, not measured 1S2473 parameters.
fn junction_volts(folded_volts: f64) -> f64 {
    let mut lower = -1.;
    let mut upper = 1.;
    for _ in 0..56 {
        let voltage = (lower + upper) * 0.5;
        let balance = (folded_volts - voltage) / 120_000. + (-15. - voltage) / 240_000.
            - voltage / 47_000.
            - 4e-9 * (voltage / 0.045_f64).sinh();
        if balance > 0. {
            lower = voltage;
        } else {
            upper = voltage;
        }
    }
    (lower + upper) * 0.5
}

/// Integrate the piecewise-linear interpolant exactly at runtime.
pub fn write_tables(source: &mut String) {
    let mut integral = 0.;
    let mut previous = 0.;
    const SEGMENTS: usize = 1024;
    writeln!(source, "pub static SHAPER: [(f64,f64);{}]=[", SEGMENTS + 1).unwrap();
    for index in 0..=SEGMENTS {
        let phase = index as f64 / SEGMENTS as f64;
        let voltage = junction_volts(5. + 10. * (phase - 0.5).abs());
        if index != 0 {
            integral += (previous + voltage) / (2. * SEGMENTS as f64);
        }
        writeln!(source, "({voltage:?},{integral:?}),").unwrap();
        previous = voltage;
    }
    source.push_str("];\n");

    // Symmetric Blackman-windowed sinc for the 4:1 output stage.
    let mut taps = [0.; 65];
    let cutoff = 0.46 / 4.;
    for (index, tap) in taps.iter_mut().enumerate() {
        let distance = index as f64 - 32.;
        let angle = TAU * distance / 64.;
        let window = 0.42 + 0.5 * angle.cos() + 0.08 * (2. * angle).cos();
        *tap = window
            * if index == 32 {
                2. * cutoff
            } else {
                (TAU * cutoff * distance).sin() / (std::f64::consts::PI * distance)
            };
    }
    let sum: f64 = taps.iter().sum();
    let weights = taps.map(|tap| (tap / sum) as f32);
    writeln!(source, "pub const DECIMATION_WEIGHTS:[f32;65]={weights:?};").unwrap();
}
