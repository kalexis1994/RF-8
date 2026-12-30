use super::*;
use crate::Rf8Processor;
use rackforge_plugin_sdk::{MidiEvent, Processor};

fn glide() -> Rf8Processor {
    let mut synth = Rf8Processor::default();
    assert!(synth.prepare(48000., 4096, 0, 1));
    assert!(synth.load_preset("modern-01"));
    synth
}

fn edge(frame: u32, key: u8, down: bool) -> MidiEvent {
    MidiEvent::new(frame, [if down { 144 } else { 128 }, key, 96], 3).unwrap()
}

#[test]
fn module_capacitors_start_apart_and_never_rephase_on_gate_edges() {
    let mut synth = glide();
    let phases = |synth: &Rf8Processor| {
        synth
            .performance
            .voices
            .each_ref()
            .map(|voice| {
                let mut pair = voice.oscillators;
                [
                    pair.master.advance(0., 0.).start,
                    pair.slave.advance(0., 0.).start,
                ]
            })
            .as_flattened()
            .to_vec()
    };
    let initial = phases(&synth);
    for (i, &phase) in initial.iter().enumerate() {
        assert!((0.0..1.).contains(&phase));
        assert!(!initial[..i].contains(&phase));
    }
    synth.process(&[], &mut [0.; 137], &[], &[], 137, 0, 1);
    let running = phases(&synth);
    assert_ne!(initial, running);
    for (i, voice) in synth.performance.voices.iter_mut().enumerate() {
        voice.start(48 + i as u8, i as u64 + 1);
    }
    assert_eq!(running, phases(&synth));
    synth.reset();
    assert_eq!(initial, phases(&synth));
}

#[test]
fn short_chord_releases_continue_the_pitch_sweep_while_the_vca_is_open() {
    let trajectory = |release: bool, previous_times: bool| {
        let mut synth = glide();
        if previous_times {
            synth.set_parameter(ENVELOPE_ONE_DECAY as u32, 0.53);
            synth.set_parameter(ENVELOPE_ONE_RELEASE as u32, 0.);
        }
        let chord = [48, 55, 60, 64];
        let notes = chord.map(|key| edge(0, key, true));
        let off = chord.map(|key| edge(0, key, false));
        synth.process(&[], &mut [0.; 2880], &notes, &[], 2880, 0, 1);
        let pitch = |synth: &Rf8Processor| -> [f64; 4] {
            std::array::from_fn(|i| 12. * synth.performance.voices[i].oscillators.pitch[1].volts)
        };
        let initial = pitch(&synth);
        let mut output = [0.; 96];
        synth.process(
            &[],
            &mut output,
            if release { &off } else { &[] },
            &[],
            96,
            0,
            1,
        );
        assert!(output.iter().any(|v| v.abs() > 0.01));
        let after = pitch(&synth);
        std::array::from_fn::<_, 4, _>(|i| after[i] - initial[i])
    };
    let held = trajectory(false, false);
    let released = trajectory(true, false);
    let abrupt = trajectory(true, true);
    println!(
        "VCO-2 change in two milliseconds, semitones: held {held:?}, released {released:?}, 0.33 timing {abrupt:?}"
    );
    for i in 0..4 {
        assert!(abrupt[i] > 5.);
        assert!(released[i] > 0. && released[i] < 0.5);
        assert!((held[i] - released[i]).abs() < 0.01);
    }
}

#[test]
fn repeated_eight_note_chords_are_independent_of_host_block_size() {
    let render = |block: usize| {
        let mut synth = glide();
        let mut audio = vec![0.; 10000];
        for (index, samples) in audio.chunks_mut(block).enumerate() {
            let start = index * block;
            let mut events = Vec::new();
            for (frame, pressed) in [(127, true), (3136, false), (4096, true), (8111, false)] {
                if (start..start + samples.len()).contains(&frame) {
                    events.extend(
                        [40, 47, 52, 55, 60, 64, 67, 72]
                            .map(|key| edge((frame - start) as u32, key, pressed)),
                    );
                }
            }
            synth.process(&[], samples, &events, &[], samples.len() as u32, 0, 1);
        }
        audio
    };
    let reference = render(4096);
    assert_eq!(reference, render(127));
    assert!(reference.iter().all(|x| x.is_finite() && x.abs() < 0.95));
    for passage in [&reference[127..3136], &reference[4096..8111]] {
        assert!(passage.iter().any(|x| x.abs() > 0.1));
    }
}

#[test]
fn first_chord_does_not_charge_the_filter_through_an_open_amplifier() {
    let mut synth = glide();
    // Recreate the fast attack and bypassed HPF that exposed the startup step.
    for (index, value) in [
        (ENVELOPE_ONE_RELEASE, 0.58),
        (HIGHPASS_CUTOFF, 0.),
        (RESONANCE, 0.),
        (OSCILLATOR_MIX, 0.44),
        (FILTER_CUTOFF, 0.82),
        (FILTER_SLOPE, 1.),
        (KEYBOARD_TRACKING, 0.),
        (PWM_SOURCE, 0.),
        (LFO_RATE_HZ, 0.58),
        (VCA_LEVEL, 0.52),
        (ENVELOPE_TWO_ATTACK, 0.23),
        (ENVELOPE_TWO_SUSTAIN, 0.61),
        (PITCH_ENVELOPE_DEPTH, -0.67),
        (ENVELOPE_ONE_DECAY, 0.58),
        (PULSE_WIDTH, 0.5),
        (PULSE_WIDTH_MODULATION, 0.82),
    ] {
        assert!(synth.set_parameter(index as u32, value));
    }
    let notes = [46, 70, 74, 79].map(|key| edge(0, key, true));
    synth.process(&[], &mut [0.; 512], &[], &[], 512, 0, 1);
    let mut attack = [0.; 4800];
    synth.process(&[], &mut attack[..2400], &notes, &[], 2400, 0, 1);
    synth.process(&[], &mut attack[2400..], &[], &[], 2400, 0, 1);
    let mean = attack.iter().sum::<f32>() / attack.len() as f32;
    let rms = (attack.iter().map(|x| x * x).sum::<f32>() / attack.len() as f32).sqrt();
    assert!(rms > 0.08 && mean.abs() < 0.04, "RMS {rms}, mean {mean}");
}

#[test]
fn glide_keeps_rising_through_the_first_second() {
    let mut synth = glide();
    let mut buffer = [0.; 2400];
    let notes = [edge(0, 79, true)];
    let mut pitch_hz = Vec::new();
    for block in 0..24 {
        let events = if block == 0 { &notes[..] } else { &[] };
        synth.process(&[], &mut buffer, events, &[], 2400, 0, 1);
        let voice = synth.performance.voices.iter().find(|v| v.gate).unwrap();
        let volts = voice.oscillators.pitch[1].volts;
        pitch_hz.push(frequency_hz(volts, 440.));
    }
    println!("D1 G5 VCO-2 at 50 ms intervals {pitch_hz:?}");
    assert!(pitch_hz.windows(2).all(|pair| pair[0] < pair[1]));
    assert!((650.0..850.0).contains(&pitch_hz[11]));
    assert!((1050.0..1350.0).contains(&pitch_hz[23]));
}

#[test]
fn glide_chord_speaks_in_the_first_fifteen_milliseconds() {
    let mut synth = glide();
    let notes = [46, 70, 74, 79].map(|key| edge(0, key, true));
    let power = |samples: &[f32]| {
        samples.iter().map(|sample| sample * sample).sum::<f32>() / samples.len() as f32
    };
    for delay in [0, 512, 2048] {
        synth.reset();
        if delay > 0 {
            synth.process(&[], &mut vec![0.; delay], &[], &[], delay as u32, 0, 1);
        }
        let mut chord = [0.; 3840];
        synth.process(&[], &mut chord, &notes, &[], 3840, 0, 1);
        // Compare 5â€“15 ms with 40â€“80 ms. A 100 ms average masks a slow onset.
        let early = power(&chord[240..720]);
        let body = power(&chord[1920..]);
        let relative_db = 10. * (early / body).log10();
        assert!(
            body > 0.001 && (-10.0..3.0).contains(&relative_db),
            "{delay}: {relative_db} dB"
        );
    }
}
