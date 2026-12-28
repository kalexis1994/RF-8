//! Observe both IR3R01s at note boundaries, before any new sample is rendered.
use super::*;
use crate::{Rf8Processor, parameters::*};
use rackforge_plugin_sdk::Processor;

fn event(synth: &mut Rf8Processor, bytes: [u8; 3]) {
    synth.performance.handle_midi(bytes, 3, &synth.parameters);
}

fn advance(synth: &mut Rf8Processor) {
    synth.process(&[], &mut [0.; 512], &[], &[], 512, 0, 1);
}

fn instrument(assignment: f64) -> Rf8Processor {
    let mut synth = Rf8Processor::default();
    let timing =
        EnvelopeTiming::from_seconds([0.001; 5], [0.1; 5], [0.001, 0.1, 0.3, 0.6, 1.]).unwrap();
    synth.set_envelope_timing([timing; 2]);
    for index in [
        ENVELOPE_ONE_RELEASE,
        ENVELOPE_TWO_RELEASE,
        LOWER_ENVELOPE_ONE_RELEASE,
        LOWER_ENVELOPE_TWO_RELEASE,
    ] {
        synth.set_parameter(index as u32, 1.);
    }
    synth.set_parameter(ASSIGN_MODE as u32, assignment);
    synth.set_parameter(KEY_MODE as u32, 1.);
    synth
}

#[test]
fn solo_preserves_both_contours_and_updates_key_follow_on_descent_and_return() {
    let mut synth = instrument(0.);
    event(&mut synth, [144, 72, 100]);
    advance(&mut synth);
    for (message, key) in [
        ([144, 48, 100], 48),
        ([144, 79, 100], 48),
        ([128, 48, 0], 72),
        ([128, 72, 0], 79),
    ] {
        let before = synth.performance.voices;
        event(&mut synth, message);
        for slot in [0, 4] {
            let voice = &synth.performance.voices[slot];
            assert!(voice.gate);
            assert_eq!(voice.key, key);
            for (chip, previous) in voice.envelopes.iter().zip(before[slot].envelopes) {
                assert_eq!(chip.phase, Phase::SustainTracking);
                assert_eq!(chip.volts, previous.volts);
                assert_eq!(chip.key_rate, chip.calibration.key_rate(key));
                assert_eq!(chip.key, key);
            }
            assert_eq!(voice.age, before[slot].age);
        }
        advance(&mut synth);
    }
    event(&mut synth, [128, 79, 0]);
    advance(&mut synth);
    let remaining = synth.performance.voices[0].envelopes;
    event(&mut synth, [144, 60, 100]);
    for (chip, tail) in synth.performance.voices[0].envelopes.iter().zip(remaining) {
        assert_eq!(tail.phase, Phase::Release);
        assert_eq!(chip.phase, Phase::Attack);
        assert_eq!(chip.volts, tail.volts);
    }
}

#[test]
fn poly_two_retriggers_reused_pairs_from_charge_and_damps_only_surplus_tails() {
    let mut synth = instrument(3.);
    for note in [60, 64, 67] {
        event(&mut synth, [144, note, 100]);
    }
    advance(&mut synth);
    for note in [67, 60, 64] {
        event(&mut synth, [128, note, 0]);
    }
    advance(&mut synth);
    let before = synth.performance.voices;
    event(&mut synth, [144, 72, 100]);
    for slot in [0, 4] {
        let voice = &synth.performance.voices[slot];
        assert_eq!(voice.key, 72);
        for (chip, tail) in voice.envelopes.iter().zip(before[slot].envelopes) {
            assert_eq!(tail.phase, Phase::Release);
            assert!(tail.volts > 0.);
            assert_eq!(chip.volts, tail.volts);
            assert_eq!(chip.phase, Phase::Attack);
        }
    }
    advance(&mut synth);
    for slot in [1, 2, 5, 6] {
        for chip in synth.performance.voices[slot].envelopes {
            assert!(chip.volts < 1e-6);
        }
    }
}
