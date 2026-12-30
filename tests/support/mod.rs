use rackforge_plugin_sdk::{MidiEvent, Processor};
use rf8::Rf8Processor;
use rustfft::{FftPlanner, num_complex::Complex};
use std::f64::consts::TAU;

pub const RATE_HZ: usize = 48_000;

pub fn render_dry_chord<const NOTES: usize>(
    preset: &str,
    keys: [u8; NOTES],
    duration_ms: usize,
) -> Vec<f32> {
    let mut synth = Rf8Processor::default();
    assert!(synth.prepare(RATE_HZ as f64, 512, 0, 1));
    assert!(synth.load_preset(preset));
    synth.process(&[], &mut [0.; 512], &[], &[], 512, 0, 1);
    let notes = keys.map(|key| MidiEvent::new(0, [144, key, 96], 3).unwrap());
    let mut audio = vec![0.; RATE_HZ * duration_ms / 1000];
    for (index, samples) in audio.chunks_mut(512).enumerate() {
        let events = if index == 0 { &notes[..] } else { &[] };
        let frames = samples.len() as u32;
        synth.process(&[], samples, events, &[], frames, 0, 1);
    }
    audio
}

pub struct Spectrum {
    power: Vec<f64>,
    frames: usize,
}

impl Spectrum {
    pub fn measure(samples: &[f32]) -> Self {
        let frames = samples.len();
        let mut windowed: Vec<_> = samples
            .iter()
            .enumerate()
            .map(|(index, sample)| {
                let phase = TAU * index as f64 / (frames - 1) as f64;
                Complex::new(f64::from(*sample) * (0.5 - 0.5 * phase.cos()), 0.)
            })
            .collect();
        FftPlanner::new()
            .plan_fft_forward(frames)
            .process(&mut windowed);
        let power = windowed[..=frames / 2]
            .iter()
            .map(|bin| bin.norm_sqr())
            .collect();
        Self { power, frames }
    }

    pub fn band(&self, low_hz: usize, high_hz: usize) -> &[f64] {
        let bin = |hz: usize| (hz * self.frames).div_ceil(RATE_HZ);
        &self.power[bin(low_hz)..bin(high_hz)]
    }

    pub fn share_db(&self, low_hz: usize, high_hz: usize) -> f64 {
        let selected = self.band(low_hz, high_hz).iter().sum::<f64>();
        10. * (selected / self.power.iter().sum::<f64>()).log10()
    }
}
