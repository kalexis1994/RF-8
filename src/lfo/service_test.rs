//! Section 22, VCO-1 at A2 (8 feet), square modulation at the two plateaus.
use crate::{Rf8Processor, parameters::*};
use rackforge_plugin_sdk::{MidiEvent, Processor};

fn pitch_hz(window: &[f32], rate: usize) -> f64 {
    let crossings: Vec<_> = window
        .windows(2)
        .enumerate()
        .filter(|(_, pair)| pair[0] < 0. && pair[1] >= 0.)
        .map(|(i, pair)| i as f64 + f64::from(-pair[0] / (pair[1] - pair[0])))
        .collect();
    assert!(crossings.len() >= 10);
    (crossings.len() - 1) as f64 * rate as f64 / (crossings.last().unwrap() - crossings[0])
}

#[test]
fn scanned_vibrato_reaches_the_service_ratio_at_the_audio_output() {
    const RATE: usize = 48000;
    for mode in [1., 2.] {
        let mut synth = Rf8Processor::default();
        assert!(synth.prepare(RATE as f64, 128, 0, 1));
        let mut panel = PANEL_DEFAULTS;
        for (index, value) in [
            (CONTROL_PATH, mode),
            (MASTER_TUNE_HZ, 442.),
            (OSCILLATOR_MIX, 0.),
            (OSCILLATOR_ONE_WAVEFORM, 1.),
            (VIBRATO_DEPTH, 12.),
            (LFO_RATE_HZ, 2.),
            (LFO_SHAPE, 2.),
            (FILTER_CUTOFF, 1.),
            (RESONANCE, 0.),
            (FILTER_ENVELOPE_DEPTH, 0.),
            (FILTER_LFO_DEPTH, 0.),
            (ENVELOPE_TWO_ATTACK, 0.),
            (ENVELOPE_TWO_SUSTAIN, 1.),
        ] {
            panel[index] = value;
        }
        for (i, value) in panel.into_iter().enumerate() {
            assert_eq!(
                synth.set_parameter(i as u32, value.into()),
                i != TUNING_PROGRESS
            );
        }
        synth.reset();
        let mut audio = vec![0.; RATE / 3];
        let on = [MidiEvent::new(0, [144, 69, 96], 3).unwrap()];
        for (i, block) in audio.chunks_mut(128).enumerate() {
            let events = if i == 0 { &on[..] } else { &[] };
            synth.process(&[], block, events, &[], block.len() as u32, 0, 1);
        }
        let high = pitch_hz(&audio[RATE / 20..RATE / 9], RATE);
        let low = pitch_hz(&audio[RATE / 5..RATE / 3], RATE);
        println!("Control path {mode}: {low:.4} to {high:.4} Hz");
        assert!((high / 884. - 1.).abs() < 0.001);
        assert!((low / 221. - 1.).abs() < 0.001);
        assert!((high / low - 4.).abs() < 0.002);
    }
}
