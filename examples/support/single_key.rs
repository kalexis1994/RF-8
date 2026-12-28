//! The same MIDI gate drives both the bank survey and individual comparisons.
use rackforge_plugin_sdk::{MidiEvent, Processor};
use rf8::Rf8Processor;

const BLOCK: usize = 128;
pub const VELOCITY: u8 = 96;

pub fn render(id: &str, key: u8, rate: u32, gate: usize, release: usize) -> Vec<f32> {
    let mut synth = Rf8Processor::default();
    assert!(synth.prepare(rate as f64, BLOCK as u32, 0, 1));
    assert!(synth.load_preset(id));
    let mut audio = vec![0.; gate + release];
    let (held, tail) = audio.split_at_mut(gate);
    for (segment, event) in [(held, [0x90, key, VELOCITY]), (tail, [0x80, key, 0])] {
        let events = [MidiEvent::new(0, event, 3).unwrap()];
        for (index, block) in segment.chunks_mut(BLOCK).enumerate() {
            let midi = if index == 0 { &events[..] } else { &[] };
            synth.process(&[], block, midi, &[], block.len() as u32, 0, 1);
        }
    }
    assert!(audio.iter().all(|v| v.is_finite() && v.abs() <= 1.), "{id}");
    audio
}

pub fn rms(samples: &[f32]) -> f64 {
    (samples.iter().map(|&v| f64::from(v).powi(2)).sum::<f64>() / samples.len() as f64).sqrt()
}
