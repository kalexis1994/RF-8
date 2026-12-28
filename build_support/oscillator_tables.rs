use std::{f64::consts::TAU, fmt::Write};

mod sine_shaper;

pub fn write_tables(source: &mut String) {
    sine_shaper::write_transfer(source);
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
