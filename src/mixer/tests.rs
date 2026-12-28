use super::*;

pub(super) fn settings(position: f32, board: f32, waveform: f32) -> Parameters {
    let mut parameters = PANEL_DEFAULTS;
    parameters[MIXER_BOARD] = board;
    parameters[OSCILLATOR_MIX] = position;
    parameters[OSCILLATOR_ONE_WAVEFORM] = waveform;
    parameters[OSCILLATOR_TWO_WAVEFORM] = waveform;
    parameters
}

fn plateau(parameters: &Parameters, rate: f32, source: [f64; 2]) -> f64 {
    let rates = Coefficients::new(parameters, rate);
    let levels = rates.advance(&mut Default::default())[0];
    let mut mixer = SourceMixer::default();
    for _ in 0..16 {
        mixer.tp4_volts([SelectorSample::held(source); SUBSTEPS], levels, &rates);
    }
    mixer.feedback_volts
}

#[test]
fn isolated_pulses_hit_service_level_and_the_other_source_is_silent() {
    for rate in [8000., 44100., 48000., 96000., 384000.] {
        for board in [0., 1.] {
            for channel in 0..2 {
                let parameters = settings(channel as f32, board, 2.);
                let mut selected = [0.; 2];
                selected[channel] = 10.;
                let high = plateau(&parameters, rate, selected);
                let leak = plateau(&parameters, rate, [selected[1], selected[0]]);
                assert!((high - 10.).abs() < 0.0001, "{board} {channel} {high}");
                assert!(leak.abs() < 1e-7, "{board} {channel} {leak}");
            }
        }
    }
}

#[test]
fn controller_sweep_is_monotonic_and_revision_changes_the_center() {
    for board in [0., 1.] {
        let mut previous = [11., -1.];
        for step in 0..=100 {
            let p = settings(step as f32 / 100., board, 2.);
            let levels = Coefficients::new(&p, 48000.).advance(&mut Default::default())[0];
            let outputs = [[10., 0.], [0., 10.]].map(|input| plateau(&p, 48000., input));
            assert!(outputs[0] <= previous[0] + 1e-8 && outputs[1] >= previous[1] - 1e-8);
            if step % 25 == 0 {
                println!(
                    "board {board} {step}% LM23/25 {:.5?}, pulse TP4 {outputs:.5?}",
                    levels.volts
                );
            }
            if step == 50 {
                let difference_db = 20. * (outputs[0] / outputs[1]).log10();
                if board == 0. {
                    assert!(difference_db.abs() < 0.1);
                    assert!(outputs.iter().all(|x| (6.7..7.).contains(x)));
                } else {
                    assert!((2.5..4.).contains(&difference_db));
                }
            }
            previous = outputs;
        }
    }
}

#[test]
fn fractional_pulse_edges_integrate_currents_and_sine_is_bipolar() {
    let settings = settings(1., 0., 2.);
    let partial = plateau(&settings, 48000., [0., 2.5]);
    assert!((partial - 2.5).abs() < 0.0001);
    let mut sine = settings;
    sine[OSCILLATOR_TWO_WAVEFORM] = 0.;
    let high = plateau(&sine, 48000., [0., 5.]);
    assert!((high + plateau(&sine, 48000., [0., -5.])).abs() < 1e-10);
    assert!(plateau(&sine, 48000., [0., 2.5]) > high / 2.);
    assert!(plateau(&settings, 48000., [0., 0.]).abs() < 1e-10);
}

#[test]
fn feedback_preserves_window_area_and_limits_overload() {
    for rate in [8000., 44100., 96000., 384000.] {
        let coefficients = Coefficients::new(&settings(0.5, 0., 2.), rate);
        let mut mixer = SourceMixer::default();
        let mean = mixer.sum(10., &coefficients);
        let times = 1e6 / (f64::from(rate) * SUBSTEPS as f64);
        assert!((mean - 10. * (1. + (-times).exp_m1() / times)).abs() < 1e-10);
        assert!((mixer.feedback_volts - 10. * (1. - (-times).exp())).abs() < 1e-10);
        for sign in [-1., 1.] {
            for _ in 0..100 {
                assert!(mixer.sum(sign * 50., &coefficients).abs() <= 13.5);
            }
            assert!((mixer.feedback_volts - sign * 13.5).abs() < 1e-10);
        }
    }
}

#[test]
fn unison_saw_level_depends_on_phase_and_source_loading() {
    let measure = |mix, phase: f64| {
        let coefficients = Coefficients::new(&settings(mix, 0., 1.), 48000.);
        let levels = coefficients.advance(&mut Default::default())[0];
        let mut mixer = SourceMixer::default();
        let mut sum = 0.;
        let mut squares = 0.;
        // 240 Hz, 800 circuit samples per period. Discard the first period.
        for frame in 0..400 {
            let sources = std::array::from_fn(|step| {
                let t = ((frame * SUBSTEPS + step) as f64 + 0.5) / 800.;
                SelectorSample::held([10. * t.fract(), 10. * (t + phase).fract()])
            });
            let output = mixer.tp4_volts(sources, levels, &coefficients);
            if frame >= 200 {
                for volts in output {
                    sum += volts;
                    squares += volts * volts;
                }
            }
        }
        ((squares - sum * sum / 800.) / 800.).sqrt()
    };
    let reference = measure(0., 0.);
    let db = [0., 0.125, 0.25, 0.5].map(|phase| 20. * (measure(0.5, phase) / reference).log10());
    println!("TP4 saw AC RMS solo {reference:.5} V, center dB by phase {db:.5?}");
    assert!((2.50..2.60).contains(&db[0]));
    assert!(db[0] > db[1] && db[1] > db[2] && db[2] > db[3] && db[3] < 0.);
}

#[test]
fn a_replacement_modifies_only_the_remaining_early_controller() {
    let mut p = settings(0.5, 2., 2.);
    p[NOISE_BOARD] = 1.;
    p[LOWER_NOISE_BOARD] = 1.;
    assert_eq!(
        Revision::pair(&p),
        [Revision::GroundedR21, Revision::Revised]
    );
    let [modified, revised] = Coefficients::new(&p, 48000.).advance(&mut Default::default());
    let original =
        Coefficients::new(&settings(0.5, 1., 2.), 48000.).advance(&mut Default::default())[0];
    println!("Grounded R21 LM23/25 {:.5?}", modified.volts);
    assert!(modified.volts[1] > original.volts[1]);
    assert!(modified.volts[1] < revised.volts[1]);
    p[LOWER_NOISE_BOARD] = 0.;
    assert_eq!(Revision::pair(&p), [Revision::Early; 2]);
}

#[test]
fn actual_a2_pulse_stays_calibrated_through_both_selector_paths() {
    use crate::oscillator::{Modulation, OscillatorPair, PitchPath};
    for rate in [44100., 48000., 96000.] {
        for choice in [0., 1.] {
            let mut p = settings(choice, 0., 2.);
            for (index, value) in [
                (OSCILLATOR_SYNC, 0.),
                (CROSS_MODULATION, 0.),
                (OSCILLATOR_ONE_OCTAVE, 0.),
                (OSCILLATOR_TWO_SEMITONES, 0.),
                (OSCILLATOR_TWO_LOW_RANGE, 0.),
                (PULSE_WIDTH, 0.5),
                (MASTER_TUNE_HZ, 442.),
            ] {
                p[index] = value;
            }
            let pitch = PitchPath::new(&p, rate);
            let motion = Modulation {
                pulse_width_lfo: 0.,
                bend_octaves: 0.,
                common_pitch_octaves: 0.,
                vibrato_octaves: 0.,
                noise_volts: [0.; SUBSTEPS],
            };
            let mut oscillators = OscillatorPair::default();
            let mut mixer = SourceMixer::default();
            let coefficients = Coefficients::new(&p, rate);
            let levels = coefficients.advance(&mut Default::default())[0];
            let mut low = f64::INFINITY;
            let mut high = f64::NEG_INFINITY;
            // JP-8 A2 is the 442 Hz reference key in the service convention.
            for _ in 0..(rate as usize / 50) {
                let sources = oscillators.selector_samples(&p, &pitch, 69, 0., motion);
                for volts in mixer.tp4_volts(sources, levels, &coefficients) {
                    low = low.min(volts);
                    high = high.max(volts);
                }
            }
            assert!(low.abs() < 1e-6);
            assert!((high - low - 10.).abs() < 0.0001);
        }
    }
}
