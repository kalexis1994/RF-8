//! Gate-relative envelope and spectral measurements on unnormalized audio.
use super::{Result, single_key::rms};
use rustfft::{FftPlanner, num_complex::Complex};
use std::f64::consts::TAU;

pub struct Window {
    pub start_ms: u32,
    pub level_db: f64,
    pub centroid_hz: Option<f64>,
    pub treble_db: Option<f64>,
}

pub struct Profile {
    pub peak_db: f64,
    pub gate_db: f64,
    pub rise_ms: f64,
    pub early_db: f64,
    pub tail_db: f64,
    pub windows: Vec<Window>,
}

fn db(amplitude: f64) -> f64 {
    20. * amplitude.max(1e-6).log10()
}

pub fn analyze(audio: &[f32], rate: u32, gate: usize) -> Result<Profile> {
    let held = &audio[..gate];
    let gate_db = db(rms(held));
    if gate_db <= -90. {
        return Err("No usable gate signal".into());
    }
    let step = (rate as usize + 100) / 200;
    let levels: Vec<_> = held.chunks_exact(step).map(rms).collect();
    let top = levels.iter().copied().fold(0., f64::max);
    let crossing = |fraction: f64| {
        levels
            .iter()
            .position(|&level| level >= top * fraction)
            .unwrap()
    };
    let rise_ms = (crossing(0.9) - crossing(0.1)) as f64 * step as f64 * 1000. / rate as f64;
    let window_length = rate as usize / 20;
    let fft_size = window_length.next_power_of_two();
    let fft = FftPlanner::new().plan_fft_forward(fft_size);
    let mut bins = vec![Complex::default(); fft_size];
    let taper: Vec<_> = (0..window_length)
        .map(|i| 0.5 - 0.5 * (TAU * i as f64 / (window_length - 1) as f64).cos())
        .collect();
    let mut windows = Vec::new();
    // Anchor every window at the specified gate, including non-integer kHz rates.
    for n in 0.. {
        let start = n * rate as usize / 20;
        let Some(slice) = audio.get(start..start + window_length) else {
            break;
        };
        let level_db = db(rms(slice));
        let mut total = 0.;
        let mut high = 0.;
        let mut weighted = 0.;
        if level_db > gate_db - 50. {
            bins.fill(Complex::default());
            for ((out, &sample), weight) in bins.iter_mut().zip(slice).zip(&taper) {
                out.re = f64::from(sample) * weight;
            }
            fft.process(&mut bins);
            for (i, bin) in bins.iter().take(fft_size / 2).enumerate() {
                let hz = i as f64 * rate as f64 / fft_size as f64;
                if !(40.0..=12_000.).contains(&hz) {
                    continue;
                }
                let power = bin.norm_sqr();
                total += power;
                weighted += hz * power;
                if hz >= 2000. {
                    high += power;
                }
            }
        }
        windows.push(Window {
            start_ms: n as u32 * 50,
            level_db,
            centroid_hz: (total > 0.).then(|| weighted / total),
            treble_db: (total > 0.).then(|| db((high / total).sqrt())),
        });
    }
    Ok(Profile {
        peak_db: db(audio.iter().map(|v| v.abs()).fold(0., f32::max).into()),
        gate_db,
        rise_ms,
        early_db: db(rms(&held[..rate as usize / 10])),
        tail_db: db(rms(&audio[gate..])),
        windows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_changes_preserve_spectral_shape_and_rise() {
        for rate in [44100, 48000, 96000] {
            let gate = rate as usize;
            let tone: Vec<_> = (0..gate * 2)
                .map(|i| {
                    if i >= gate {
                        return 0.;
                    }
                    let phase = TAU * 500. * i as f64 / f64::from(rate);
                    let envelope = (i as f64 / gate as f64 * 5.).min(1.);
                    ((phase.sin() + 0.5 * (6. * phase).sin()) * 0.4 * envelope) as f32
                })
                .collect();
            let a = analyze(&tone, rate, gate).unwrap();
            let b = analyze(
                &tone.iter().map(|v| v * 0.5).collect::<Vec<_>>(),
                rate,
                gate,
            )
            .unwrap();
            assert!((a.gate_db - b.gate_db - 6.0206).abs() < 0.001);
            assert!((a.rise_ms - 160.).abs() < 6.);
            assert_eq!(a.rise_ms, b.rise_ms);
            let window = &a.windows[8];
            assert!((window.centroid_hz.unwrap() - 1000.).abs() < 1.);
            assert_eq!(window.centroid_hz, b.windows[8].centroid_hz);
            assert!((window.treble_db.unwrap() + 6.9897).abs() < 0.01);
            assert!(a.windows[22].centroid_hz.is_none());
            assert!(analyze(&vec![0.; gate * 2], rate, gate).is_err());
        }
    }
}
