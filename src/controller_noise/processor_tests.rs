use crate::{NoiseCalibration, Rf8Processor, parameters::*};
use rackforge_plugin_sdk::{MidiEvent, ParameterEvent, Processor};

fn instrument() -> Rf8Processor {
    let mut synth = Rf8Processor::default();
    assert!(synth.prepare(44100., 4096, 0, 1));
    for (index, value) in [
        (OSCILLATOR_TWO_WAVEFORM, 3.),
        (OSCILLATOR_MIX, 1.),
        (LFO_SHAPE, 3.),
        (LFO_RATE_HZ, 40.),
        (FILTER_LFO_DEPTH, 0.3),
    ] {
        assert!(synth.set_parameter(index as u32, value));
    }
    synth
}

#[test]
fn noise_and_range_events_are_sample_accurate_across_blocks() {
    let notes: Vec<_> = (60..68)
        .map(|key| MidiEvent::new(0, [144, key, 100], 3).unwrap())
        .collect();
    let edits = |frame| {
        [NOISE_BOARD, OSCILLATOR_TWO_LOW_RANGE].map(|index| ParameterEvent {
            frame,
            index: index as u32,
            value: 1.,
        })
    };
    let mut full = [0.; 2048];
    let mut split = [0.; 2048];
    instrument().process(&[], &mut full, &notes, &edits(719), 2048, 0, 1);
    let mut synth = instrument();
    synth.process(&[], &mut split[..719], &notes, &[], 719, 0, 1);
    synth.process(&[], &mut split[719..], &[], &edits(0), 1329, 0, 1);
    assert!(full == split);
    assert!(full[1000..].iter().any(|x| x.abs() > 0.001));
}

#[test]
fn muting_the_lower_controller_changes_only_voices_five_through_eight() {
    let render = |count: u8, mute: bool| {
        let mut synth = instrument();
        let nominal = NoiseCalibration::default();
        if mute {
            synth.set_noise_calibration([nominal, nominal.with_source_ratio(0.).unwrap()]);
        }
        let notes: Vec<_> = (60..60 + count)
            .map(|key| MidiEvent::new(0, [144, key, 100], 3).unwrap())
            .collect();
        let mut output = [0.; 1024];
        synth.process(&[], &mut output, &notes, &[], 1024, 0, 1);
        output
    };
    assert!(render(4, false) == render(4, true));
    assert!(render(5, false) != render(5, true));
}
