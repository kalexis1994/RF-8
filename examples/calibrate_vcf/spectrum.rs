//! Pitch-following harmonic measurements on the three SawFiltered notes.
use super::Result;
use rustfft::{FftPlanner, num_complex::Complex};
use std::{f64::consts::TAU, path::Path};

pub const RATE: usize = 44100;
pub const FRAMES: usize = 26;
const FFT: usize = 32768;
const HALF_WINDOW: usize = RATE * 40 / 1000;
pub const LENGTH: usize = FRAMES * RATE / 10 + HALF_WINDOW;

#[derive(Clone, Copy)]
pub struct Note {
    pub take: u8,
    pub key: u8,
    pub partials: usize,
}

pub fn read_audio(file: &Path, rate: usize, frames: usize) -> Result<Vec<f32>> {
    let mut reader =
        hound::WavReader::open(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let spec = reader.spec();
    if spec.channels != 1
        || spec.sample_rate != rate as u32
        || spec.bits_per_sample != 16
        || spec.sample_format != hound::SampleFormat::Int
    {
        return Err(format!("Expected mono 16-bit PCM at {rate} Hz").into());
    }
    let audio = reader
        .samples::<i16>()
        .take(frames)
        .map(|s| s.map(|v| f32::from(v) / 32768.))
        .collect::<hound::Result<Vec<_>>>()?;
    if audio.len() != frames || audio.iter().any(|v| v.abs() >= 0.9999) {
        return Err("Truncated or near-clipped recording".into());
    }
    Ok(audio)
}

impl Note {
    pub fn octaves(self) -> f64 {
        (f64::from(self.key) - 60.) / 12.
    }
    fn fundamental(self) -> f64 {
        440. * ((f64::from(self.key) - 69.) / 12.).exp2()
    }
    pub fn read(self, root: &Path) -> Result<Spectrum> {
        let file = root.join(format!("Synth SawFiltered{}.wav", self.take));
        let audio = read_audio(&file, RATE, LENGTH)?;
        self.measure(&audio)
    }

    pub fn measure(self, audio: &[f32]) -> Result<Spectrum> {
        if audio.len() < LENGTH
            || audio[..LENGTH]
                .iter()
                .any(|v| !v.is_finite() || v.abs() >= 0.9999)
        {
            return Err("Truncated, non-finite or near-clipped signal".into());
        }
        let mut planner = FftPlanner::new();
        let fft = planner.plan_fft_forward(FFT);
        let mut bins = vec![Complex::default(); FFT];
        let mut levels = Vec::with_capacity(FRAMES * self.partials);
        let mut pitches = Vec::with_capacity(FRAMES);
        let bin_hz = RATE as f64 / FFT as f64;
        let nominal = self.fundamental() / bin_hz;
        let window: Vec<_> = (0..2 * HALF_WINDOW)
            .map(|i| 0.5 - 0.5 * (TAU * i as f64 / (2 * HALF_WINDOW - 1) as f64).cos())
            .collect();
        let scale = 2. / window.iter().sum::<f64>();
        for frame in 1..=FRAMES {
            let start = frame * RATE / 10 - HALF_WINDOW;
            bins.fill(Complex::default());
            for ((bin, sample), weight) in bins.iter_mut().zip(&audio[start..]).zip(&window) {
                bin.re = f64::from(*sample) * weight;
            }
            fft.process(&mut bins);
            let magnitude = |i: usize| bins[i].norm();
            let center = nominal.round() as usize;
            let peak = (center - 12..=center + 12)
                .max_by(|&a, &b| magnitude(a).total_cmp(&magnitude(b)))
                .unwrap();
            let (left, middle, right) = (magnitude(peak - 1), magnitude(peak), magnitude(peak + 1));
            let carrier = peak as f64 + 0.5 * (left - right) / (left - 2. * middle + right);
            if !(0.98..=1.02).contains(&(carrier / nominal)) || middle * scale < 0.001 {
                return Err(
                    format!("Unusable fundamental in take {}, frame {frame}", self.take).into(),
                );
            }
            pitches.push(carrier * bin_hz);
            for h in 1..=self.partials {
                let address = carrier * h as f64;
                let i = address as usize;
                let amplitude =
                    scale * (magnitude(i) + address.fract() * (magnitude(i + 1) - magnitude(i)));
                if amplitude < 1e-5 {
                    return Err(format!("Weak H{h} in take {}, frame {frame}", self.take).into());
                }
                levels.push(20. * amplitude.log10());
            }
        }
        Ok(Spectrum {
            note: self,
            pitches,
            levels,
        })
    }
}

pub const LOW: Note = Note {
    take: 3,
    key: 48,
    partials: 20,
};
pub const MIDDLE: Note = Note {
    take: 1,
    key: 60,
    partials: 16,
};
pub const HIGH: Note = Note {
    take: 2,
    key: 72,
    partials: 10,
};

pub struct Spectrum {
    pub note: Note,
    pub pitches: Vec<f64>,
    pub levels: Vec<f64>,
}

pub fn seconds(frame: usize) -> f64 {
    (frame + 1) as f64 / 10.
}

// Remove a frame-wide level and a fixed spectrum. This retains only motion.
pub fn center(values: &mut [f64], width: usize) {
    let mut means = vec![0.; width];
    for row in values.chunks_exact_mut(width) {
        let mean = row.iter().sum::<f64>() / width as f64;
        for (value, total) in row.iter_mut().zip(&mut means) {
            *value -= mean;
            *total += *value;
        }
    }
    let count = (values.len() / width) as f64;
    for (value, total) in values.iter_mut().zip(means.iter().cycle()) {
        *value -= total / count;
    }
}

pub fn rms(values: &[f64]) -> f64 {
    (values.iter().map(|v| v * v).sum::<f64>() / values.len() as f64).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_silence_truncation_and_invalid_samples() {
        let mut audio = vec![0.; LENGTH];
        assert!(LOW.measure(&audio).is_err());
        assert!(LOW.measure(&audio[..100]).is_err());
        for value in [1., f32::NAN] {
            audio[0] = value;
            assert!(LOW.measure(&audio).is_err());
        }
    }
    #[test]
    fn removes_static_spectrum_and_overall_gain() {
        let mut values = [1., -2., 4., 5., 2., 8., -5., -8., -2.];
        center(&mut values, 3);
        assert!(rms(&values) < 1e-10);
    }
}
