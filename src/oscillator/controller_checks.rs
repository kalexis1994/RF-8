use super::calibration::PITCH_STEP_VOLTS;
use super::*;

const STILL: Modulation = Modulation {
    pulse_width_lfo: 0.,
    bend_octaves: 0.,
    common_pitch_octaves: 0.,
    vibrato_octaves: 0.,
    noise_volts: [0.; crate::oscillator::SUBSTEPS],
};

#[test]
fn low_range_follows_the_controller_instead_of_the_played_key() {
    let mut settings = PANEL_DEFAULTS;
    settings[OSCILLATOR_TWO_LOW_RANGE] = 1.;
    settings[OSCILLATOR_TWO_CENTS] = 0.;
    for range in [-12., 0., 12., 24.] {
        settings[OSCILLATOR_TWO_SEMITONES] = range;
        let path = PitchPath::new(&settings, 48000.);
        let target = |key, motion| {
            Controls::read(&Default::default(), &settings, &path, key, 0., motion).targets[1]
        };
        let voltage = target(36, STILL);
        assert_eq!(voltage, target(96, STILL));
        let bend = Modulation {
            common_pitch_octaves: 0.125,
            ..STILL
        };
        assert!((target(48, bend) - voltage - 0.125).abs() < 1e-12);
        let measured = frequency_hz(voltage, path.reference_hz);
        let nominal = 440. * 2_f64.powf(-2.75 + f64::from(range) / 12. - 3.055);
        let cents = 1200. * (measured / nominal).log2();
        println!("LOW {range:+} semitones, {measured:.6} Hz, {cents:+.6} cents");
        assert!(cents.abs() < 600. * PITCH_STEP_VOLTS + 0.01);
        let mut trimmed = settings;
        trimmed[OSCILLATOR_TWO_CENTS] = 25.;
        trimmed[MASTER_TUNE_HZ] = 442.;
        let tuned = PitchPath::new(&trimmed, 48000.);
        let result = Controls::read(&Default::default(), &trimmed, &tuned, 65, 0., STILL);
        let ratio = frequency_hz(result.targets[1], tuned.reference_hz) / measured;
        assert!((ratio - 442. / 440. * 2_f64.powf(25. / 1200.)).abs() < 1e-10);
    }
}

#[test]
fn shaper_swing_and_dc_at_low_frequency() {
    let path = PitchPath::new(&PANEL_DEFAULTS, 48000.);
    let mut sine = waveform_conversion::SineStage::default();
    let mut triangle = waveform_conversion::TriangleStage::default();
    let mut core = Integrator::default();
    let mut low = [10_f64; 2];
    let mut high = [-10_f64; 2];
    let mut dc = [0.; 2];
    const PERIOD: usize = 19200;
    for step in 0..2 * PERIOD {
        let sweep = core.advance(charging_current(10.), path.substep_seconds);
        let outputs = [
            sine.output(sweep.mean(Tap::SineJunction), path.sine_feedback),
            triangle.output(sweep.mean(Tap::Triangle), path.triangle_feedback),
        ];
        if step >= PERIOD {
            for (index, output) in outputs.into_iter().enumerate() {
                low[index] = low[index].min(output);
                high[index] = high[index].max(output);
                dc[index] += output / PERIOD as f64;
            }
        }
    }
    println!("10 Hz sine/triangle min {low:.6?}, max {high:.6?}, DC {dc:.6?} V");
    assert!((dc[1] - 5.).abs() < 1e-6);
    assert!(high[1] - low[1] > 9.99);
    assert!(low[0] < -4. && high[0] > 4. && dc[0].abs() < 0.1);
}

#[test]
fn shaper_feedback_preserves_charge_and_area_across_subdivision() {
    for resistance in [10e3, 100e3] {
        let mut full = -0.2;
        let mut split = full;
        let whole =
            crate::rc_feedback::RcFeedback::new(5e-6, resistance, 100e-12).advance(&mut full, 0.37);
        let section = crate::rc_feedback::RcFeedback::new(1e-6, resistance, 100e-12);
        let sum: f64 = (0..5).map(|_| section.advance(&mut split, 0.37)).sum();
        assert!((split - full).abs() < 1e-12);
        assert!((sum / 5. - whole).abs() < 1e-12);
    }
}

#[test]
fn noise_reaches_every_mixer_substep_and_modulates_the_master() {
    let mut settings = PANEL_DEFAULTS;
    settings[OSCILLATOR_TWO_WAVEFORM] = 3.;
    settings[CROSS_MODULATION] = 1.;
    let path = PitchPath::new(&settings, 48000.);
    let motion = Modulation {
        noise_volts: [-1., 2., 1., 3.],
        ..STILL
    };
    let mut pair = OscillatorPair::default();
    let selected = pair.selector_samples(&settings, &path, 69, 0., motion);
    for (output, volts) in selected.into_iter().zip(motion.noise_volts) {
        assert!((output.volts[1] - f64::from(volts)).abs() < 1e-12);
    }
    let master = |motion| {
        OscillatorPair::default()
            .selector_samples(&settings, &path, 69, 0., motion)
            .map(|pair| pair.volts[0])
    };
    assert_ne!(master(motion), master(STILL));
}

#[test]
fn bend_switches_isolate_each_pitch_summing_node() {
    for (one, two) in [(0., 0.), (1., 0.), (0., 1.), (1., 1.)] {
        let mut settings = PANEL_DEFAULTS;
        settings[BEND_VCO_ONE] = one;
        settings[BEND_VCO_TWO] = two;
        let path = PitchPath::new(&settings, 48000.);
        let targets = |bend_octaves| {
            Controls::read(
                &Default::default(),
                &settings,
                &path,
                60,
                0.,
                Modulation {
                    bend_octaves,
                    ..STILL
                },
            )
            .targets
        };
        let rest = targets(0.);
        let raised = targets(0.25);
        for (index, enabled) in [one, two].into_iter().enumerate() {
            assert!((raised[index] - rest[index] - 0.25 * f64::from(enabled)).abs() < 1e-12);
        }
    }
}
