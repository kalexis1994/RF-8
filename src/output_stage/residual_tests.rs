use super::*;
use crate::Rf8Processor;
use rackforge_plugin_sdk::{ParameterEvent, Processor};

fn reference_settings() -> Parameters {
    let mut p = FACTORY_PROGRAMS[0].1;
    p[OUTPUT_NOISE] = 1.;
    p[LINE_LOAD_KOHMS] = 12.;
    p[XLR_LOAD_OHMS] = 24000.;
    p
}

#[test]
fn connector_noise_matches_the_report_under_the_rms_assumption() {
    let mut p = reference_settings();
    let mut worst = 0_f64;
    for rate in [8000, 44100, 48000, 96000, 192000, 384000] {
        for (index, target) in [(0, -77.), (2, -80.)] {
            p[OUTPUT_JACK] = index as f32;
            let circuit = Circuit::new(&p, rate as f32);
            let mut board = Board::default();
            let mut energy = 0.;
            let frames = 65536;
            for n in 0..frames + 4096 {
                let value = board.render([[0.; SUBSTEPS]; 2], &circuit) as f64;
                // Undo the digital safety limiter and fixed host gain.
                let volts = value / (1. - value * value).sqrt() / circuit.monitor_gain as f64;
                if n >= 4096 {
                    energy += volts * volts;
                }
            }
            let rms = (energy / frames as f64).sqrt();
            let dbfs = 20. * (rms / 7.75).log10();
            worst = worst.max((dbfs - target).abs());
            if rate == 48000 {
                println!(
                    "Lynx reference jack {index}, {:.2} uV RMS, {dbfs:.3} dBFS",
                    rms * 1e6
                );
            }
        }
    }
    println!("Lynx maximum RMS deviation {worst:.4} dB");
    assert!(worst < 0.15);
}

#[test]
fn noise_is_local_to_the_reported_connectors_and_follows_the_output_load() {
    let p = reference_settings();
    let direct = Circuit::new(&p, 48000.);
    let mut padded = p;
    padded[LINE_PAD] = 1.;
    padded[XLR_LOAD_OHMS] = 600.;
    let padded = Circuit::new(&padded, 48000.);
    let mut a = residual::Noise::default();
    let mut b = residual::Noise::default();
    for jack in [Jack::Mix, Jack::Balanced, Jack::Line, Jack::Phones] {
        let ratio = match jack {
            Jack::Mix => 1. / 9.2,
            Jack::Balanced => (600. / 1260.) / (24000. / 24660.),
            _ => 0.,
        };
        for _ in 0..256 {
            let first = a.sample(jack, direct.residual.as_ref());
            let second = b.sample(jack, padded.residual.as_ref());
            if ratio == 0. {
                assert_eq!(first, 0.);
            }
            assert!((second - first * ratio).abs() < 1e-9);
        }
    }
}

#[test]
fn v13_migrates_silently_and_the_reference_round_trips_and_resets() {
    let mut synth = Rf8Processor::default();
    for &(name, values) in FACTORY_PROGRAMS {
        let mut old = b"RF8\x0d".to_vec();
        for value in &values[..67] {
            old.extend(value.to_le_bytes());
        }
        assert!(synth.load_state(&old), "{name}");
        assert_eq!(synth.parameters[OUTPUT_NOISE], 0.);
        let mut silent = [0.; 128];
        synth.process(&[], &mut silent, &[], &[], 128, 0, 1);
        assert_eq!(silent, [0.; 128]);
        assert!(synth.set_parameter(OUTPUT_NOISE as u32, 1.));
        let mut state = [0; 4 + 4 * PARAMETER_COUNT];
        assert_eq!(synth.save_state(&mut state), Some(state.len()));
        assert_eq!(&state[..4], b"RF8\x0f");
        assert_eq!(&state[4..272], &old[4..]);
        assert!(synth.load_state(&state));
        assert_eq!(synth.parameters[OUTPUT_NOISE], 1.);
        assert!(!synth.load_state(&state[..272]));
    }
    let mut full = [0.; 512];
    let mut split = [0.; 512];
    let mute = ParameterEvent {
        frame: 300,
        index: OUTPUT_LEVEL as u32,
        value: 0.,
    };
    synth.process(&[], &mut full, &[], &[mute], 512, 0, 1);
    assert!(full[..300].iter().any(|v| v.abs() > 1e-6));
    assert!(full[300..].iter().all(|v| *v == 0.));
    synth.reset();
    synth.set_parameter(
        OUTPUT_LEVEL as u32,
        FACTORY_PROGRAMS.last().unwrap().1[OUTPUT_LEVEL] as f64,
    );
    synth.process(&[], &mut split[..113], &[], &[], 113, 0, 1);
    synth.process(&[], &mut split[113..300], &[], &[], 187, 0, 1);
    assert_eq!(full, split);
}
