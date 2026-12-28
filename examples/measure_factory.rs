//! Print a reproducible single-key reference for matching hardware recordings.
#[path = "support/single_key.rs"]
mod single_key;
use single_key::{VELOCITY, render, rms};

const SAMPLE_RATE: usize = 48_000;

fn measure(id: &str, key: u8) {
    let audio = render(id, key, SAMPLE_RATE as u32, SAMPLE_RATE, SAMPLE_RATE);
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
