//! Measure a pulse train at the audio output. Do not fold widths above 50%.
use std::f64::consts::TAU;

pub const RATE_HZ: usize = 48000;

#[derive(Debug)]
pub struct Cycle {
    pub seconds: f64,
    pub duty: f64,
    pub cents: f64,
}

fn peak_position(slope: &[f64], index: usize) -> f64 {
    let before = slope[index - 1];
    let after = slope[index + 1];
    let curvature = before - 2. * slope[index] + after;
    let offset = if curvature == 0. {
        0.
    } else {
        0.5 * (before - after) / curvature
    };
    index as f64 + offset.clamp(-0.5, 0.5)
}

pub fn measure(
    audio: &[f32],
    carrier_hz: f64,
    end_seconds: f64,
) -> Result<Vec<Cycle>, &'static str> {
    const RADIUS: usize = 7;
    let kernel: [f64; 2 * RADIUS + 1] =
        std::array::from_fn(|i| 0.5 - 0.5 * (TAU * i as f64 / (2 * RADIUS) as f64).cos());
    let smooth: Vec<_> = audio
        .windows(kernel.len())
        .map(|window| {
            window
                .iter()
                .zip(&kernel)
                .map(|(&v, weight)| f64::from(v) * weight)
                .sum::<f64>()
        })
        .collect();
    let slope: Vec<_> = smooth
        .iter()
        .zip(smooth.iter().skip(RADIUS))
        .map(|(left, right)| right - left)
        .collect();
    let threshold = 0.002 * slope.iter().copied().fold(0., f64::max);
    let period = (RATE_HZ as f64 / carrier_hz).round() as usize;
    let mut cycles = Vec::new();
    let mut previous = None;
    for i in period..slope.len().saturating_sub(period) {
        if slope[i] <= threshold
            || slope[i] < slope[i - 1]
            || slope[i] <= slope[i + 1]
            || slope[i - period / 2..i + period / 2]
                .iter()
                .any(|&v| v > slope[i])
        {
            continue;
        }
        if let Some(start) = previous {
            let span = (i - start) as f64 / period as f64;
            if span < 0.78 {
                continue;
            }
            if (0.88..=1.12).contains(&span) {
                let rising = peak_position(&slope, start);
                let seconds = (rising + 1.5 * RADIUS as f64) / RATE_HZ as f64;
                let falling = (start + 1..i)
                    .min_by(|&a, &b| slope[a].total_cmp(&slope[b]))
                    .unwrap();
                let frames = peak_position(&slope, i) - rising;
                if seconds >= 0.05 && seconds < end_seconds && slope[falling] < -threshold {
                    cycles.push(Cycle {
                        seconds,
                        duty: (peak_position(&slope, falling) - rising) / frames,
                        cents: 1200. * (RATE_HZ as f64 / frames / carrier_hz).log2(),
                    });
                }
            }
        }
        previous = Some(i);
    }
    if (cycles.len() as f64) < 0.95 * (end_seconds - 0.05) * carrier_hz {
        return Err("Insufficient paired pulse edges in the analysis window");
    }
    Ok(cycles)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguishes_reset_polarity_and_rejects_missing_cycles() {
        let mut pulse: Vec<_> = (0..RATE_HZ)
            .map(|i| if i % 400 < 100 { 1. } else { -1. })
            .collect();
        for duty in [0.25, 0.75] {
            let cycles = measure(&pulse, 120., 0.9).unwrap();
            assert!(
                cycles
                    .iter()
                    .all(|c| (c.duty - duty).abs() < 1e-6 && c.cents.abs() < 1e-6)
            );
            pulse.iter_mut().for_each(|v| *v = -*v);
        }
        pulse[..RATE_HZ / 2].fill(0.);
        assert!(measure(&pulse, 120., 0.9).is_err());
        assert!(measure(&[], 120., 0.9).is_err());
    }
}
