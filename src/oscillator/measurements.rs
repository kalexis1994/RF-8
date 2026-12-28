use super::calibration::PITCH_STEP_VOLTS;
use super::*;

const RATES: [f32; 3] = [44100., 48000., 96000.];
const STILL: Modulation = Modulation {
    pulse_width_lfo: 0.,
    bend_octaves: 0.,
    common_pitch_octaves: 0.,
    vibrato_octaves: 0.,
    noise_volts: [0.; crate::oscillator::SUBSTEPS],
};

#[test]
fn reset_intervals_follow_service_and_reserved_keys() {
    for rate in RATES {
        let mut worst_cents = 0_f64;
        for (key, target) in [
            (57, 221.),
            (81, 884.),
            (105, 3536.),
            (45, 110.5),
            (93, 1768.),
        ] {
            let frequency =
                frequency_hz(OscillatorCalibration::default().key_voltage(key, 0.), 442.);
            let mut core = Integrator::default();
            let mut previous_reset = None;
            let mut intervals = 0;
            for frame in 0..rate as usize / 8 {
                let sweep = core.advance(charging_current(frequency), 1. / f64::from(rate));
                if sweep.start + sweep.cycles >= 1. {
                    let reset = frame as f64 + (1. - sweep.start) / sweep.cycles;
                    if let Some(previous) = previous_reset {
                        let measured: f64 = f64::from(rate) / (reset - previous);
                        assert!(1200. * (measured / frequency).log2().abs() < 0.01);
                        let cents = 1200. * (measured / target).log2().abs();
                        assert!(cents < 600. * PITCH_STEP_VOLTS + 0.01);
                        worst_cents = worst_cents.max(cents);
                        intervals += 1;
                    }
                    previous_reset = Some(reset);
                }
            }
            assert!(intervals >= 10);
        }
        println!("{rate} Hz, maximum tuning error {worst_cents:.6} cents");
    }
}

#[test]
fn section_eleven_uses_the_c2_key_at_two_feet() {
    let mut parameters = PANEL_DEFAULTS;
    parameters[CONTROL_PATH] = 1.;
    parameters[MASTER_TUNE_HZ] = 442.;
    parameters[OSCILLATOR_ONE_OCTAVE] = 2.;
    parameters[OSCILLATOR_ONE_WAVEFORM] = 2.;
    parameters[PWM_SOURCE] = 1.;
    parameters[PULSE_WIDTH] = 0.;
    parameters[PITCH_ENVELOPE_DEPTH] = 0.;
    for rate in RATES {
        let board = crate::module_controller::Board::new(
            &parameters,
            rate,
            &Default::default(),
            crate::ScanCalibration::module(),
        );
        let path = &board.rates.pitch_path;
        let controls = Controls::read(&Default::default(), &board.settings, path, 60, 0., STILL);
        let frequency = frequency_hz(controls.targets[0], path.reference_hz);
        assert!((frequency - 1051.26).abs() < 0.3);
        let Tap::Pulse(duty) = controls.first_tap else {
            panic!("Expected VCO-1 pulse")
        };
        assert!((duty - MINIMUM_DUTY).abs() < 1e-7);
        let mut core = Integrator::default();
        core.advance(charging_current(frequency), 0.413 / frequency);
        let mut remaining = 1. / frequency;
        let mut space_seconds = 0.;
        while remaining > 0. {
            let duration = remaining.min(1. / f64::from(rate));
            let sweep = core.advance(charging_current(frequency), duration);
            // TP4 polarity changes on later units. Measure the narrow interval.
            space_seconds += duration * sweep.mean(controls.first_tap) / 10.;
            remaining -= duration;
        }
        println!("{rate} Hz, pulse space {:.6} us", space_seconds * 1e6);
        assert!((space_seconds - 30e-6).abs() < 0.2e-6);
    }
}

#[test]
fn low_range_pulse_drives_three_octaves_at_half_depth() {
    let mut parameters = PANEL_DEFAULTS;
    parameters[OSCILLATOR_TWO_LOW_RANGE] = 1.;
    parameters[OSCILLATOR_TWO_SEMITONES] = 0.;
    parameters[OSCILLATOR_TWO_CENTS] = 0.;
    parameters[OSCILLATOR_TWO_WAVEFORM] = 2.;
    parameters[LOW_BASE_HZ] = 2.;
    parameters[OSCILLATOR_SYNC] = 0.;
    parameters[PULSE_WIDTH] = 0.5;
    parameters[CROSS_MODULATION] = 0.5;
    for rate in RATES {
        let path = PitchPath::new(&parameters, rate);
        let mut controls = Controls::read(&Default::default(), &parameters, &path, 69, 0., STILL);
        let base = controls.targets[0];
        let other_key = Controls::read(&Default::default(), &parameters, &path, 81, 0., STILL);
        assert_eq!(controls.targets[1], other_key.targets[1]);
        assert!((frequency_hz(controls.targets[1], path.reference_hz) - 2.).abs() < 1e-9);
        let mut pair = OscillatorPair::default();
        let high = controls.second_tap;
        for (tap, octaves) in [
            (Tap::Noise(0.), 0.),
            (high, 3.),
            (Tap::Pulse(0.), 0.),
            (Tap::Noise(-5.), -1.5),
            (Tap::Noise(5.), 1.5),
        ] {
            controls.second_tap = tap;
            let initial = pair.pitch[0].volts;
            for step in 1..=(0.004 / path.substep_seconds) as usize {
                assert!(
                    pair.advance(&controls, &path)
                        .volts
                        .into_iter()
                        .all(f64::is_finite)
                );
                if step > 1 && initial != 0. {
                    let expected = base
                        + octaves
                        + (initial - base - octaves)
                            * (-f64::from(step as u32) * path.substep_seconds / 200e-6).exp();
                    assert!((pair.pitch[0].volts - expected).abs() < 1e-8);
                }
            }
            let ratio = frequency_hz(pair.pitch[0].volts, path.reference_hz)
                / frequency_hz(base, path.reference_hz);
            assert!((ratio / octaves.exp2() - 1.).abs() < 0.001);
            if octaves == 3. {
                println!("{rate} Hz, high ratio {ratio:.8}");
            }
        }
    }
}

#[test]
fn envelope_polarity_and_destination_route_before_pitch_smoothing() {
    let mut parameters = PANEL_DEFAULTS;
    let path = PitchPath::new(&parameters, 48000.);
    for destination in 0..=2 {
        parameters[PITCH_MODULATION_TARGET] = destination as f32;
        for polarity in [-1., 1.] {
            parameters[PITCH_ENVELOPE_DEPTH] = polarity;
            let read = |level| {
                Controls::read(&Default::default(), &parameters, &path, 60, level, STILL).targets
            };
            for (index, voltage) in read(1.).into_iter().enumerate() {
                let expected = if destination == 0 || destination == index + 1 {
                    3. * polarity
                } else {
                    0.
                };
                assert!((voltage - read(0.)[index] - f64::from(expected)).abs() < 1e-10);
            }
        }
    }
}

#[test]
fn synchronized_low_pulse_compensates_the_service_range_change() {
    for rate in RATES {
        let mut settings = PANEL_DEFAULTS;
        settings[MASTER_TUNE_HZ] = 442.;
        settings[OSCILLATOR_TWO_LOW_RANGE] = 1.;
        settings[OSCILLATOR_TWO_SEMITONES] = 0.;
        settings[OSCILLATOR_TWO_CENTS] = 0.;
        settings[OSCILLATOR_SYNC] = 1.;
        settings[OSCILLATOR_TWO_WAVEFORM] = 2.;
        settings[PULSE_WIDTH] = 0.5;
        let mut pair = OscillatorPair::default();
        let mut frequencies = [0.; 2];
        // Service section 10, A0 at 2 feet, then 16 feet with X-MOD at 5.
        for (index, (octaves, depth)) in [(2., 0.), (-1., 0.5)].into_iter().enumerate() {
            settings[OSCILLATOR_ONE_OCTAVE] = octaves;
            settings[CROSS_MODULATION] = depth;
            let path = PitchPath::new(&settings, rate);
            let controls = Controls::read(&Default::default(), &settings, &path, 45, 0., STILL);
            let steps_per_second = rate as usize * SUBSTEPS;
            for _ in 0..steps_per_second / 100 {
                pair.advance(&controls, &path);
            }
            let phase = |mut core: Integrator| core.advance(0., 0.).start;
            let mut prior = phase(pair.master);
            let mut turns = 0.;
            for _ in 0..steps_per_second / 10 {
                pair.advance(&controls, &path);
                let current = phase(pair.master);
                turns += (current - prior).rem_euclid(1.);
                prior = current;
            }
            frequencies[index] = turns * 10.;
        }
        println!(
            "{rate} Hz, service range change {:.6} to {:.6} Hz",
            frequencies[0], frequencies[1]
        );
        assert!((frequencies[0] / 442. - 1.).abs() < 0.001);
        assert!((frequencies[1] / frequencies[0] - 1.).abs() < 0.001);
    }
}
