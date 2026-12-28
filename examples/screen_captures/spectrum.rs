//! Spectral statistics apply only to a selected region of a recording.
use rustfft::{FftPlanner, num_complex::Complex};
use std::f64::consts::TAU;

pub struct Spectrum {
    pub centroid_hz: f64,
    pub high_share_db: f64,
    pub harmonic_share: f64,
    pub fundamental_share_db: f64,
    pub second_db: f64,
    pub third_db: f64,
}

fn ratio_db(power: f64, reference: f64) -> f64 {
    10. * (power / reference.max(1e-30)).max(1e-12).log10()
}

pub fn describe(signal: &[f64], rate: usize, hz: f64) -> Spectrum {
    let length = signal.len().min(rate);
    let start = (signal.len() - length) / 2;
    let mut bins = vec![Complex::default(); length.next_power_of_two()];
    for (i, &sample) in signal[start..start + length].iter().enumerate() {
        bins[i].re = sample * 0.5 * (1. - (TAU * i as f64 / (length - 1) as f64).cos());
    }
    FftPlanner::new()
        .plan_fft_forward(bins.len())
        .process(&mut bins);
    let resolution = rate as f64 / bins.len() as f64;
    let mut sum = 0.;
    let mut weighted = 0.;
    let mut high = 0.;
    let mut harmonic = 0.;
    let mut partials = [0.; 3];
    for (i, bin) in bins.iter().take(bins.len() / 2).enumerate() {
        let frequency = i as f64 * resolution;
        if !(25.0..=12000.).contains(&frequency) {
            continue;
        }
        let power = bin.norm_sqr();
        weighted += power * frequency;
        sum += power;
        if frequency >= 2000. {
            high += power;
        }
        if hz <= 0. {
            continue;
        }
        let number = (frequency / hz).round() as usize;
        let tolerance = (2.5 * rate as f64 / length as f64)
            .max(0.009 * frequency)
            .min(hz * 0.18);
        if number > 0 && (frequency - number as f64 * hz).abs() <= tolerance {
            harmonic += power;
            if number <= 3 {
                partials[number - 1] += power;
            }
        }
    }
    Spectrum {
        centroid_hz: weighted / sum.max(1e-30),
        high_share_db: ratio_db(high, sum),
        harmonic_share: harmonic / sum.max(1e-30),
        fundamental_share_db: ratio_db(partials[0], sum),
        second_db: ratio_db(partials[1], partials[0]),
        third_db: ratio_db(partials[2], partials[0]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separates_partial_levels_and_off_grid_energy() {
        let signal: Vec<_> = (0..48000)
            .map(|i| {
                let phase = TAU * i as f64 / 48000.;
                (200. * phase).sin()
                    + 0.5 * (400. * phase).sin()
                    + 0.25 * (600. * phase).sin()
                    + 0.5 * (2111. * phase).sin()
            })
            .collect();
        let s = describe(&signal, 48000, 200.);
        assert!((s.fundamental_share_db + 1.9382).abs() < 0.02);
        assert!((s.second_db + 6.02).abs() < 0.05);
        assert!((s.third_db + 12.04).abs() < 0.05);
        assert!((s.harmonic_share - 0.84).abs() < 0.002);
        assert!((s.high_share_db + 7.959).abs() < 0.02);
    }
}
