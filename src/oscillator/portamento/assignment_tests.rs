//! Sample the physical glide memories after the pitch holds, before modulation.
use crate::{Rf8Processor, parameters::*};
use rackforge_plugin_sdk::Processor;

fn instrument(key_mode: f64, assign_mode: f64, path: f64, glide: f64) -> Rf8Processor {
    let mut synth = Rf8Processor::default();
    for (index, value) in [
        (KEY_MODE, key_mode),
        (ASSIGN_MODE, assign_mode),
        (CONTROL_PATH, path),
        (PORTAMENTO_MODE, glide),
        (PORTAMENTO_TIME, 0.6),
        (OSCILLATOR_TWO_LOW_RANGE, 0.),
        (LOWER_OSCILLATOR_TWO_LOW_RANGE, 0.),
    ] {
        assert!(synth.set_parameter(index as u32, value));
    }
    synth
}

fn play(synth: &mut Rf8Processor, release: &[u8], attack: &[u8]) {
    for &key in release {
        synth
            .performance
            .handle_midi([128, key, 0], 3, &synth.parameters);
    }
    for &key in attack {
        synth
            .performance
            .handle_midi([144, key, 100], 3, &synth.parameters);
    }
    synth.process(&[], &mut [0.; 480], &[], &[], 480, 0, 1);
}

fn volts(synth: &Rf8Processor, slot: usize) -> [f64; 2] {
    synth.performance.voices[slot]
        .oscillators
        .glide
        .volts
        .unwrap()
}

#[test]
fn poly_two_reuses_the_same_cores_for_transposed_chords_in_play_order() {
    for path in [0., 1., 2.] {
        let mut synth = instrument(1., 3., path, 1.);
        play(&mut synth, &[], &[67, 60, 64]);
        play(&mut synth, &[60, 64, 67], &[]);
        let slots = [0, 1, 2, 4, 5, 6];
        let start = slots.map(|slot| volts(&synth, slot));
        play(&mut synth, &[], &[79, 72, 76]);
        for (slot, from) in slots.into_iter().zip(start) {
            let voice = &synth.performance.voices[slot];
            assert!(voice.gate);
            assert_eq!(voice.key, [79, 72, 76][slot % 4]);
            for (now, old) in volts(&synth, slot).into_iter().zip(from) {
                assert!(
                    (0.04..0.25).contains(&(now - old)),
                    "path {path}, slot {slot}: {old} -> {now}"
                );
            }
        }
    }
}

#[test]
fn split_upper_only_reuses_slots_on_both_sides_and_bypasses_lower_glide() {
    for path in [0., 1., 2.] {
        let mut synth = instrument(2., 3., path, 2.);
        play(&mut synth, &[], &[42, 67]);
        play(&mut synth, &[42, 67], &[]);
        let upper = volts(&synth, 0);
        let lower = volts(&synth, 4);
        play(&mut synth, &[], &[79, 54]);
        for core in 0..2 {
            assert!((0.04..0.25).contains(&(volts(&synth, 0)[core] - upper[core])));
            assert!((volts(&synth, 4)[core] - lower[core] - 1.).abs() < 0.01);
        }
    }
}

#[test]
fn solo_returns_from_the_instantaneous_pitch_mid_glide() {
    let mut synth = instrument(0., 0., 0., 1.);
    play(&mut synth, &[], &[72]);
    let start = volts(&synth, 0);
    play(&mut synth, &[], &[60]);
    let turn = volts(&synth, 0);
    play(&mut synth, &[60], &[]);
    let end = volts(&synth, 0);
    for core in 0..2 {
        assert!(turn[core] < end[core] && end[core] < start[core]);
    }
}
