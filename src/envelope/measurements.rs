use super::*;
use crate::parameters::*;

fn near(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-8, "{actual} vs {expected}");
}

fn shape(rate: f32, position: f32) -> Shape {
    let mut parameters = FACTORY_PROGRAMS[0].1;
    for index in [
        ENVELOPE_ONE_ATTACK,
        ENVELOPE_ONE_DECAY,
        ENVELOPE_ONE_RELEASE,
    ] {
        parameters[index] = position;
    }
    parameters[ENVELOPE_ONE_SUSTAIN] = 0.25;
    Controller::default().advance(&ControllerRates::new(
        &parameters,
        rate,
        &Default::default(),
    ))[0]
}

#[test]
fn fastest_charge_crosses_into_decay_within_the_same_sample() {
    for rate in [8000, 44100, 48000, 96000, 384000] {
        let controls = shape(rate as f32, 0.);
        let mut chip = Envelope::default();
        chip.trigger(60);
        for frame in 1..=rate / 400 {
            chip.advance(true, controls);
            let ms = frame as f64 * 1000. / rate as f64;
            let reference = if ms < 1. {
                15. * (1. - 3f64.powf(-ms))
            } else {
                2.5 + 7.5 * 100f64.powf(1. - ms)
            };
            near(chip.volts, reference);
        }
        let start = chip.volts;
        for _ in 0..rate / 1000 {
            chip.advance(false, controls);
        }
        near(
            chip.volts,
            start * 100f64.powf(-((rate / 1000) as f64) * 1000. / rate as f64),
        );
    }
}

#[test]
fn service_time_and_capacitance_scale_all_three_legs() {
    let controls = shape(8000., 1.);
    for (profile, multiplier) in [
        (EnvelopeCalibration::default(), 1.),
        (EnvelopeCalibration::service_reference(), 1.2),
        (
            EnvelopeCalibration::from_components(85., 1., 15.).unwrap(),
            1.25,
        ),
    ] {
        let mut chip = Envelope::default();
        chip.install(profile);
        chip.trigger(48);
        let attack_frames = (40000. * multiplier) as usize;
        let tail_frames = (80000. * multiplier) as usize;
        for _ in 0..attack_frames - 1 {
            chip.advance(true, controls);
        }
        assert!(chip.volts < 10.);
        chip.advance(true, controls);
        near(chip.volts, 10.);
        for _ in 0..tail_frames {
            chip.advance(true, controls);
        }
        near(chip.volts, 2.575);
        for _ in 0..tail_frames {
            chip.advance(false, controls);
        }
        near(chip.volts, 0.02575);
    }
}

#[test]
fn panel_loading_and_calibration_preserve_the_measured_anchors() {
    let nominal = EnvelopeTiming::default().durations([0.5; 3]);
    near(nominal[0], 0.310218215);
    near(nominal[1], 0.494816809);
    let rise = [0.001, 0.012, 0.10, 1., 6.];
    let decay = [0.002, 0.02, 0.4, 1.5, 9.];
    let release = [0.003, 0.03, 0.5, 2., 10.];
    let fitted = EnvelopeTiming::from_seconds(rise, decay, release).unwrap();
    for index in 0..5 {
        let times = fitted.durations([index as f32 / 4.; 3]);
        near(times[0], rise[index]);
        near(times[1], decay[index]);
        near(times[2], release[index]);
    }
    let mut last = [0.; 3];
    for index in 0..=1000 {
        let times = fitted.durations([index as f32 / 1000.; 3]);
        assert!(times.iter().zip(last).all(|(now, before)| *now > before));
        last = times;
    }
    assert!(EnvelopeTiming::from_seconds([0.2, 0.1, 1., 2., 3.], decay, release).is_none());
}

#[test]
fn sustain_filter_operates_before_the_decay_target_and_ignores_timing_switches() {
    let mut parameters = FACTORY_PROGRAMS[0].1;
    parameters[ENVELOPE_TWO_SUSTAIN] = 0.;
    let mut controller = Controller::default();
    let rates = |p: &Parameters| ControllerRates::new(p, 48000., &Default::default());
    controller.advance(&rates(&parameters));
    parameters[ENVELOPE_TWO_SUSTAIN] = 1.;
    parameters[ENVELOPE_TWO_KEY_FOLLOW] = 1.;
    let target = rates(&parameters);
    for frame in 1..=480 {
        let shapes = controller.advance(&target);
        near(
            shapes[1].sustain_volts,
            10. * (1. - (-(frame as f64) / 480.).exp()),
        );
        assert!(!shapes[0].key_follow && shapes[1].key_follow);
    }
}

#[test]
fn modulation_clock_scales_time_in_keyboard_order_and_keeps_sustain_fixed() {
    let profile = EnvelopeCalibration::default();
    near(profile.key_rate(36), 0.323082559);
    near(profile.key_rate(60), 0.493953867);
    near(profile.key_rate(96), 0.852403247);
    for key in 36..96 {
        assert!(profile.key_rate(key) < profile.key_rate(key + 1));
    }
    near(profile.key_rate(0), profile.key_rate(36));
    near(profile.key_rate(127), profile.key_rate(96));
    let fitted = profile
        .with_key_follow_rates([0.25, 1., 1., 1., 1., 2.])
        .unwrap();
    near(fitted.key_rate(42), 0.5);
    let mut controls = shape(48000., 0.);
    controls.key_follow = true;
    let mut chip = Envelope::default();
    chip.install(fitted);
    chip.trigger(42);
    for _ in 0..96 {
        chip.advance(true, controls);
    }
    near(chip.volts, 10.);
    for _ in 0..96 {
        chip.advance(true, controls);
    }
    near(chip.volts, 2.575);
    controls.key_follow = false;
    for _ in 0..48 {
        chip.advance(false, controls);
    }
    near(chip.volts, 0.02575);
}

#[test]
fn averaged_key_follow_matches_switched_charge_over_complete_cycles() {
    // 200 kHz gives seven sample periods per 35 us clock cycle.
    let mut controls = shape(200000., 0.);
    controls.key_follow = true;
    for key in 36..=96 {
        let mut chip = Envelope::default();
        chip.trigger(key);
        // Count comparator decisions directly on a uniform sub-cycle grid.
        let threshold = (15. / 56. + (f64::from(key) - 60.) / 12. / 27.) / (1. / 56. + 1. / 27.);
        let mut grounded = 0;
        let steps = 16384;
        for tick in 0..steps {
            let elapsed = 35e-6 * (tick as f64 + 0.5) / steps as f64;
            let ramp = |t: f64| 1. - (-t / (8200. * 3.3e-9)).exp();
            if 7.5 * ramp(elapsed) / ramp(35e-6) < threshold {
                grounded += 1;
            }
        }
        let enabled_seconds = 35e-6 * f64::from(grounded) / f64::from(steps);
        let mut switched = 0.;
        for _ in 0..28 {
            switched += (15. - switched) * (1. - 3f64.powf(-enabled_seconds / 0.001));
            for _ in 0..7 {
                chip.advance(true, controls);
            }
            assert!((chip.volts - switched).abs() < 0.0005);
        }
    }
}

#[test]
fn residual_charge_from_a_partial_attack_shortens_the_next_rise() {
    let controls = shape(48000., 0.);
    let mut chip = Envelope::default();
    chip.trigger(60);
    for _ in 0..36 {
        chip.advance(true, controls);
    }
    for _ in 0..5 {
        chip.advance(false, controls);
    }
    let residual = 15. * (1. - 3f64.powf(-0.75)) * 100f64.powf(-5. / 48.);
    near(chip.volts, residual);
    let remaining_ms = ((15. - residual) / 5.).ln() / 3f64.ln();
    assert!(remaining_ms < 1.);
    chip.trigger(60);
    for _ in 0..48 {
        chip.advance(true, controls);
    }
    near(chip.volts, 2.5 + 7.5 * 100f64.powf(remaining_ms - 1.));
}

#[test]
fn invalid_physical_data_cannot_poison_the_render_path() {
    for bad in [f64::NAN, f64::INFINITY, -1., 0., 1000.] {
        assert!(EnvelopeCalibration::from_components(bad, 1., 15.).is_none());
        assert!(EnvelopeCalibration::from_components(68., bad, 15.).is_none());
        assert!(EnvelopeCalibration::from_components(68., 1., bad).is_none());
        assert!(
            EnvelopeCalibration::default()
                .with_key_follow_rates([bad; 6])
                .is_none()
        );
        assert!(EnvelopeTiming::from_seconds([bad; 5], [1.; 5], [1.; 5]).is_none());
    }
}
