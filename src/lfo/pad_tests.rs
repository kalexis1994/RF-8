use super::*;
use crate::Rf8Processor;
use rackforge_plugin_sdk::{MidiEvent, Processor};

#[test]
fn the_auxiliary_pitch_range_is_independent_of_program_delay() {
    for (profile, up, down) in [(0., 9.8675, -9.8675), (1., 10., -9.)] {
        let mut parameters = FACTORY_PROGRAMS[0].1;
        parameters[PAD_HOLD] = 1.;
        parameters[PAD_PITCH_PROFILE] = profile;
        parameters[LFO_RATE_HZ] = 1.;
        parameters[LFO_DELAY_SECONDS] = 4.;
        parameters[LFO_SHAPE] = 2.;
        parameters[VIBRATO_DEPTH] = 12.;
        let mut controller = Controller::default();
        controller.trigger_delay();
        let rates = Rates::new(&parameters, 48000.);
        for sample in 1..=24000 {
            let frame = controller.advance(&parameters, &rates, 0., 0.);
            assert_eq!(frame.shared, 0.);
            assert_eq!(frame.vibrato_octaves, 0.);
            assert_eq!(frame.pad.filter_volts, 0.);
            if sample == 9600 || sample == 24000 {
                let measured = frame.pad.pitch_octaves * 12.;
                let expected = if sample == 9600 { down } else { up };
                assert!(
                    (measured - expected).abs() < 0.002,
                    "{measured} vs {expected}"
                );
            }
        }
    }
}

#[test]
fn c5_rise_and_fast_release_follow_their_separate_resistors() {
    let mut parameters = FACTORY_PROGRAMS[0].1;
    parameters[PAD_VCO_DEPTH] = 0.;
    parameters[PAD_VCF_DEPTH] = 1.;
    parameters[PAD_RISE_SECONDS] = 1.1;
    for rate in [8000, 44100, 96000] {
        let rates = Rates::new(&parameters, rate as f32);
        let mut pad = pad::Pad::default();
        let peak = 13.8
            * (5. / 331. / THERMAL_PAIR_VOLTS).tanh()
            * (1. / (1. + 1. / 50. + 1. / 47.))
            * 100.
            / 101.;
        for i in 1..=rate * 2 {
            let frame = pad.advance(&rates.pad, true, -5.);
            let time = f64::from(i) / f64::from(rate);
            let charge = 15. * (1. - (-time / 1.10726).exp());
            let expected = peak * ((charge - 1.2) / 13.8).max(0.);
            assert!((frame.filter_volts - expected).abs() < 1e-6);
            assert_eq!(frame.pitch_octaves, 0.);
        }
        let first = pad.advance(&rates.pad, false, -5.).filter_volts;
        assert!(first > 0. && first < peak);
        for _ in 0..rate / 1000 {
            pad.advance(&rates.pad, false, -5.);
        }
        assert_eq!(pad.advance(&rates.pad, false, -5.).filter_volts, 0.);
    }
}

#[test]
fn previous_patches_load_with_an_inactive_pad_and_keep_their_values() {
    let mut instrument = Rf8Processor::default();
    for &(_, values) in FACTORY_PROGRAMS {
        let mut previous = b"RF8\x08".to_vec();
        for value in &values[..53] {
            previous.extend(value.to_le_bytes());
        }
        instrument.set_parameter(PAD_HOLD as u32, 1.);
        assert!(instrument.load_state(&previous));
        assert_eq!(instrument.parameters, values);
        assert_eq!(&instrument.parameters[53..58], &[0., 0., 1., 0., 0.]);
        let mut saved = [0; 4 + 4 * PARAMETER_COUNT];
        assert_eq!(instrument.save_state(&mut saved), Some(saved.len()));
        assert_eq!(&saved[..4], b"RF8\x0f");
        assert_eq!(&saved[4..216], &previous[4..]);
        saved[232..236].copy_from_slice(&0.5f32.to_le_bytes());
        assert!(!instrument.load_state(&saved));
        assert_eq!(instrument.parameters, values);
    }
}

fn cc(frame: u32, value: u8) -> MidiEvent {
    MidiEvent::new(frame, [176, 80, value], 3).unwrap()
}

#[test]
fn momentary_pad_drives_both_destinations_across_block_boundaries() {
    for (pitch, filter) in [(1., 0.), (0., 0.3)] {
        let instrument = || {
            let mut processor = Rf8Processor::default();
            for (index, value) in [
                (PAD_VCO_DEPTH, pitch),
                (PAD_VCF_DEPTH, filter),
                (FILTER_LFO_DEPTH, 0.),
                (VIBRATO_DEPTH, 0.),
                (LFO_DELAY_SECONDS, 4.),
                (LFO_SHAPE, 2.),
            ] {
                processor.set_parameter(index as u32, value);
            }
            processor
        };
        let note = MidiEvent::new(0, [144, 60, 100], 3).unwrap();
        let mut original = [0.; 4096];
        let mut split = [0.; 4096];
        let mut reference = [0.; 4096];
        instrument().process(
            &[],
            &mut original,
            &[note, cc(777, 64), cc(3099, 63)],
            &[],
            4096,
            0,
            1,
        );
        let mut other = instrument();
        other.process(&[], &mut split[..777], &[note], &[], 777, 0, 1);
        other.process(
            &[],
            &mut split[777..],
            &[cc(0, 64), cc(2322, 63)],
            &[],
            3319,
            0,
            1,
        );
        assert!(original == split);
        assert!(!other.performance.lfo.pad_pressed);
        instrument().process(&[], &mut reference, &[note], &[], 4096, 0, 1);
        assert_eq!(&original[..777], &reference[..777]);
        assert!(original[900..3000] != reference[900..3000]);
    }
}
