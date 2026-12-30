//! Check D1 upstream of the stereo monitor without a recorded fixture.
use rackforge_plugin_sdk::{MidiEvent, Processor};
use rf8::Rf8Processor;
use rustfft::{FftPlanner, num_complex::Complex};
use std::f64::consts::TAU;

const RATE_HZ: usize = 48_000;

fn chord() -> Vec<f32> {
    let mut synth = Rf8Processor::default();
    assert!(synth.prepare(RATE_HZ as f64, 512, 0, 1));
    assert!(synth.load_preset("modern-01"));
    synth.process(&[], &mut [0.; 512], &[], &[], 512, 0, 1);
    let notes = [46, 70, 74, 79].map(|key| MidiEvent::new(0, [144, key, 96], 3).unwrap());
    let mut audio = vec![0.; RATE_HZ * 14 / 10];
    for (index, samples) in audio.chunks_mut(512).enumerate() {
        let events = if index == 0 { &notes[..] } else { &[] };
        let frames = samples.len() as u32;
        synth.process(&[], samples, events, &[], frames, 0, 1);
    }
    audio
}

struct Spectrum {
    power: Vec<f64>,
    frames: usize,
}

impl Spectrum {
    fn measure(samples: &[f32]) -> Self {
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

    fn band(&self, low_hz: usize, high_hz: usize) -> &[f64] {
        let bin = |hz: usize| (hz * self.frames).div_ceil(RATE_HZ);
        &self.power[bin(low_hz)..bin(high_hz)]
    }

    fn share_db(&self, low_hz: usize, high_hz: usize) -> f64 {
        let selected = self.band(low_hz, high_hz).iter().sum::<f64>();
        10. * (selected / self.power.iter().sum::<f64>()).log10()
    }
}

#[test]
fn dry_chord_preserves_attack_and_sustained_spectral_balance() {
    let samples = chord();
    // Hann windows match the listening comparison. Test the raw mono
    // signal, so stereo width and level matching cannot mask a regression.
    let attack = Spectrum::measure(&samples[..RATE_HZ / 10]);
    let sustain = Spectrum::measure(&samples[3 * RATE_HZ / 5..]);
    let presence = attack.share_db(2000, 6000);
    let treble = attack.share_db(6000, 18000);
    // Measure concentration in the strongest 1% of bins in the presence band.
    // The sweep must stay audible between stationary pulse harmonics.
    let mut upper_partials = sustain.band(1600, 3200).to_vec();
    upper_partials.sort_unstable_by(|a, b| b.total_cmp(a));
    let count = upper_partials.len().div_ceil(100);
    let concentration =
        upper_partials[..count].iter().sum::<f64>() / upper_partials.iter().sum::<f64>();
    assert!(concentration < 0.30, "Concentration {concentration}");
    let bass = sustain.share_db(35, 80);
    assert!(
        (-11.0..-8.0).contains(&presence),
        "Attack presence {presence} dB"
    );
    assert!(
        (-15.0..-10.0).contains(&treble),
        "Attack treble {treble} dB"
    );
    assert!((-17.0..-13.0).contains(&bass), "Held bass {bass} dB");
    // A broad band can hide a resonance peak paired with a loss of upper treble.
    let contrast = sustain.share_db(4800, 6500) - sustain.share_db(10_000, 17_000);
    assert!(
        (4.0..9.0).contains(&contrast),
        "Held treble contrast {contrast} dB"
    );
}
