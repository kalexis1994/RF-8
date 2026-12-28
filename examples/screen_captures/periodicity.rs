//! Find repeatable waveform periods without assuming a gate time or played key.
use rustfft::{Fft, FftPlanner, num_complex::Complex};
use std::sync::Arc;

pub struct PeriodMeter {
    rate: f64,
    forward: Arc<dyn Fft<f64>>,
    inverse: Arc<dyn Fft<f64>>,
    bins: Vec<Complex<f64>>,
    scratch: Vec<Complex<f64>>,
    energy: Vec<f64>,
    correlation: Vec<f64>,
}

#[derive(Clone, Copy, Default)]
pub struct Frame {
    pub hz: f64,
    pub similarity: f64,
    pub level: f64,
}

impl PeriodMeter {
    pub fn new(rate: usize, window: usize) -> Self {
        let mut planner = FftPlanner::new();
        let size = (2 * window).next_power_of_two();
        let forward = planner.plan_fft_forward(size);
        let inverse = planner.plan_fft_inverse(size);
        let scratch_len = forward
            .get_inplace_scratch_len()
            .max(inverse.get_inplace_scratch_len());
        Self {
            rate: rate as f64,
            forward,
            inverse,
            bins: vec![Complex::default(); size],
            scratch: vec![Complex::default(); scratch_len],
            energy: vec![0.; window + 1],
            correlation: vec![0.; rate / 27 + 2],
        }
    }
    pub fn analyze(&mut self, signal: &[f64]) -> Frame {
        let count = signal.len();
        let mean = signal.iter().sum::<f64>() / count as f64;
        self.bins.fill(Complex::default());
        for (i, &value) in signal.iter().enumerate() {
            let sample = value - mean;
            self.bins[i].re = sample;
            self.energy[i + 1] = self.energy[i] + sample * sample;
        }
        let total = self.energy[count];
        if total < 1e-14 {
            return Frame::default();
        }
        self.forward
            .process_with_scratch(&mut self.bins, &mut self.scratch);
        for bin in &mut self.bins {
            *bin = Complex::new(bin.norm_sqr(), 0.);
        }
        self.inverse
            .process_with_scratch(&mut self.bins, &mut self.scratch);
        // Normalize both overlapping spans. Zero padding excludes circular matches.
        for (lag, value) in self.correlation.iter_mut().enumerate() {
            let denominator = self.energy[count - lag] + total - self.energy[lag];
            *value = 2. * self.bins[lag].re / (self.bins.len() as f64 * denominator);
        }
        let mut frame = Frame {
            level: (total / count as f64).sqrt(),
            ..Frame::default()
        };
        let r = &self.correlation;
        let peaks = (self.rate as usize / 1800..r.len() - 1)
            .filter(|&lag| r[lag] > r[lag - 1] && r[lag] >= r[lag + 1]);
        let best = peaks.clone().map(|i| r[i]).fold(0., f64::max);
        // Prefer a shorter period over strong multiples of the fundamental.
        if let Some(i) = peaks
            .into_iter()
            .find(|&i| r[i] >= 0.94 * best && r[i] > 0.)
        {
            let shift = 0.5 * (r[i - 1] - r[i + 1]) / (r[i - 1] - 2. * r[i] + r[i + 1]);
            frame.hz = self.rate / (i as f64 + shift);
            frame.similarity = r[i];
        }
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    #[test]
    fn detects_isolated_periods_across_octaves_and_levels() {
        for rate in [44100, 48000] {
            let n = rate * 3 / 20;
            let mut meter = PeriodMeter::new(rate, n);
            assert_eq!(meter.analyze(&vec![0.; n]).hz, 0.);
            for hz in [32.7, 65.41, 130.81, 440., 1318.51] {
                let audio: Vec<_> = (0..n)
                    .map(|i| {
                        let phase = TAU * hz * i as f64 / rate as f64;
                        0.12 + 0.04 * (phase.sin() + 0.32 * (2. * phase).sin())
                    })
                    .collect();
                let result = meter.analyze(&audio);
                assert!(result.similarity > 0.99);
                assert!((1200. * (result.hz / hz).log2()).abs() < 0.5);
            }
        }
    }
}
