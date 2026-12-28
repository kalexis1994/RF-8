//! Print a reproducible single-key reference for matching hardware recordings.
use rackforge_plugin_sdk::{MidiEvent, Processor};
use rf8::Rf8Processor;

const SAMPLE_RATE: usize = 48_000;
const BLOCK: usize = 128;
const VELOCITY: u8 = 96;

fn rms(samples: &[f32]) -> f64 {
    (samples
        .iter()
        .map(|&sample| f64::from(sample).powi(2))
        .sum::<f64>()
        / samples.len() as f64)
        .sqrt()
}

fn measure(id: &str, key: u8) {
    let mut synth = Rf8Processor::default();
    assert!(synth.prepare(SAMPLE_RATE as f64, BLOCK as u32, 0, 1));
    assert!(synth.load_preset(id));
    let mut audio = vec![0.; SAMPLE_RATE * 2];
    for (second, segment) in audio.chunks_mut(SAMPLE_RATE).enumerate() {
        let event = if second == 0 {
            [0x90, key, VELOCITY]
        } else {
            [0x80, key, 0]
        };
        let gate = [MidiEvent::new(0, event, 3).unwrap()];
        for (index, block) in segment.chunks_mut(BLOCK).enumerate() {
            let events = if index == 0 { &gate[..] } else { &[] };
            synth.process(&[], block, events, &[], block.len() as u32, 0, 1);
        }
    }
    assert!(audio.iter().all(|v| v.is_finite() && v.abs() <= 1.), "{id}");
    let peak = audio.iter().map(|v| v.abs()).fold(0., f32::max);
    let onset = rms(&audio[..SAMPLE_RATE / 10]);
    let hold = rms(&audio[SAMPLE_RATE / 2..SAMPLE_RATE]);
    let tail = rms(&audio[SAMPLE_RATE..]);
    println!("{id},{key},{VELOCITY},{SAMPLE_RATE},{peak:.8},{onset:.8},{hold:.8},{tail:.8}");
}

fn main() {
    let key = std::env::args().nth(1).map_or(60, |argument| {
        argument
            .parse::<u8>()
            .ok()
            .filter(|&key| key <= 127)
            .expect("Expected MIDI key 0 through 127")
    });
    println!(
        "id,midi_key,velocity,sample_rate_hz,peak,rms_0_100_ms,rms_500_1000_ms,rms_1000_2000_ms"
    );
    for group in 1..=8 {
        for position in 1..=8 {
            measure(&format!("jp-{group}{position}"), key);
        }
    }
}
