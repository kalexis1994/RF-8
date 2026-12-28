//! Convert fitted physical quantities to RF-8 controls and exercise the actual processor.
use super::{fit::Sweep, spectrum::*};
use rackforge_plugin_sdk::{MidiEvent, Processor};
use rf8::Rf8Processor;

#[allow(dead_code)]
#[path = "../../src/parameters.rs"]
mod controls;
use controls::*;

#[allow(dead_code)]
mod bias {
    include!(concat!(env!("OUT_DIR"), "/filter_bias.rs"));
    pub fn resonance(gain: f64) -> f64 {
        let upper = BIAS
            .partition_point(|point| point[2] < gain / 3.83)
            .clamp(1, 256);
        let lower = BIAS[upper - 1][2];
        ((upper - 1) as f64 + (gain / 3.83 - lower) / (BIAS[upper][2] - lower)) / 256.
    }
}

pub fn panel(sweep: Sweep) -> [(usize, f64); 6] {
    let tap = (sweep.panel_decay() * 1000.).log10() / 4.;
    let b = 1.47 - tap;
    let decay = 0.94 * tap / (b + (b * b - 1.88 * tap * (1. - tap)).sqrt());
    [
        (
            FILTER_CUTOFF,
            0.4 + (sweep.pole_hz / 442.).log2() / 500_f64.log2(),
        ),
        (RESONANCE, bias::resonance(sweep.feedback)),
        (KEYBOARD_TRACKING, sweep.tracking),
        (FILTER_ENVELOPE_DEPTH, sweep.span_octaves / 6.),
        (ENVELOPE_ONE_DECAY, decay),
        (ENVELOPE_ONE_KEY_FOLLOW, f64::from(sweep.follow)),
    ]
}

pub fn render(sweep: Sweep, note: Note) -> Vec<f32> {
    render_note(sweep, note.key, RATE, LENGTH, None)
}

pub fn render_pulse(sweep: Sweep, width: f64) -> Vec<f32> {
    render_note(sweep, 60, 48000, 28800, Some(width))
}

fn render_note(sweep: Sweep, key: u8, rate: usize, length: usize, width: Option<f64>) -> Vec<f32> {
    let mut settings = PANEL_DEFAULTS;
    if let Some(duty) = width {
        settings[PULSE_WIDTH] = duty as f32;
        settings[PWM_SOURCE] = 1.;
    }
    for (index, value) in panel(sweep).into_iter().chain([
        (CONTROL_PATH, 1.),
        (FILTER_SLOPE, f64::from(sweep.steep)),
        (
            OSCILLATOR_ONE_WAVEFORM,
            if width.is_some() { 2. } else { 1. },
        ),
        (OSCILLATOR_MIX, 0.),
        (VIBRATO_DEPTH, 0.),
        (HIGHPASS_CUTOFF, 0.),
        (FILTER_LFO_DEPTH, 0.),
        (FILTER_ENVELOPE_SOURCE, 0.),
        (ENVELOPE_ONE_ATTACK, 0.),
        (ENVELOPE_ONE_SUSTAIN, 0.),
        (ENVELOPE_TWO_ATTACK, 0.),
        (ENVELOPE_TWO_SUSTAIN, 1.),
    ]) {
        assert!((MINIMUM[index]..=MAXIMUM[index]).contains(&(value as f32)));
        settings[index] = value as f32;
    }
    let mut synth = Rf8Processor::default();
    assert!(synth.prepare(rate as f64, 128, 0, 1));
    for (index, value) in settings.into_iter().enumerate() {
        assert!(synth.set_parameter(index as u32, value.into()));
    }
    synth.reset();
    let gate = [MidiEvent::new(0, [144, key, 96], 3).unwrap()];
    let mut audio = vec![0.; length];
    for (index, block) in audio.chunks_mut(128).enumerate() {
        let events = if index == 0 { &gate[..] } else { &[] };
        synth.process(&[], block, events, &[], block.len() as u32, 0, 1);
    }
    audio
}
