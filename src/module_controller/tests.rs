use super::panel::dac_volts;
use super::*;
use crate::{OscillatorCalibration, voice::Voice};

#[test]
fn all_23_routes_round_trip_active_codes_and_canonicalize_dead_zones() {
    for (i, index) in ROUTES.into_iter().enumerate() {
        assert!(!ROUTES[..i].contains(&index));
        let profile = ScanCalibration::module();
        for code in 0..=255 {
            let volts = 5. * f64::from(code) / 256.;
            let setting = profile.depth(index, volts, 1.);
            let clipped = match index {
                PITCH_ENVELOPE_DEPTH if code <= 14 => 0,
                OSCILLATOR_TWO_CENTS => code.clamp(5, 250),
                _ => code,
            };
            assert_eq!(
                profile.command_volts(
                    index,
                    if index == PULSE_WIDTH_MODULATION {
                        code as f32 / 255.
                    } else {
                        setting
                    }
                ),
                f64::from(clipped) * 5. / 256.,
                "route {index} code {code}"
            );
        }
    }
    assert_eq!(dac_volts(OSCILLATOR_TWO_CENTS, 0.), 2.5);
    assert!(decode(FILTER_ENVELOPE_DEPTH, 2., -1.) < 0.);
    assert_eq!(
        dac_volts(ENVELOPE_ONE_ATTACK, 0.5),
        (255. * crate::envelope::loaded_wiper(0.5)).round() * 5. / 256.
    );
    assert_eq!(dac_volts(LFO_RATE_HZ, 1.415), 2.5);
}

#[test]
fn one_hot_errors_change_only_the_relevant_codes_and_resolution() {
    for bits in [8, 12, 14] {
        let step = (if bits == 8 { 5. } else { 10. }) / (1 << bits) as f64;
        let zero = 0.0001;
        let mut readings: Vec<_> = (0..bits).map(|i| zero + step * (1 << i) as f64).collect();
        readings[2] += step * 0.125;
        let trim = ScanCalibration::module()
            .with_converter_readings(zero, &readings)
            .unwrap()
            .converter;
        for code in 0..(1 << bits) - 1 {
            let v = step * code as f64;
            let target = zero + v + if code & 4 == 0 { 0. } else { step * 0.125 };
            assert!((trim.apply(v, bits) - target).abs() < 1e-12);
            assert_eq!(trim.apply(v, 16), v);
        }
    }
    assert!(
        ScanCalibration::module()
            .with_converter_readings(0., &[f64::NAN; 8])
            .is_none()
    );
    assert!(
        ScanCalibration::module()
            .with_converter_readings(0., &[1.; 9])
            .is_none()
    );
    for (slot, aperture) in [(0., 1.), (20., 21.), (f64::NAN, 10.), (10., 0.)] {
        assert!(ScanCalibration::from_measurements(slot, aperture, 180., 1., 0., 0.).is_none());
    }
}

#[test]
fn acquisition_matches_direct_integration_including_the_repeated_pole() {
    let mut worst = 0f64;
    for (slots, series, farads, slot, aperture) in
        [(32, 1000., 10e-9, 160., 40.), (16, 0., 33e-9, 80., 64.)]
    {
        let tau = (series + 180.) * farads;
        for dac in [1., tau * 1e6, slot / 8.] {
            for width in [aperture, slot] {
                let profile =
                    ScanCalibration::from_measurements(slot, width, 180., dac, 140., -1.2).unwrap();
                let path = Acquisition::new(profile, slots, series, farads);
                let mut cell = 1.2 - 140e-12 * (slot * slots as f64 - width) * 1e-6 / farads;
                let dt = width * 1e-6 / 65536.;
                let mut source = 4. + (0.8 - 4.) * (-(slot - width) / dac).exp();
                for _ in 0..65536 {
                    let dv = (4. - source) / (dac * 1e-6);
                    let dc = (source - cell) / tau;
                    cell += dt * (source + 0.5 * dt * dv - cell - 0.5 * dt * dc) / tau;
                    source += dt * (4. - source - 0.5 * dt * dv) / (dac * 1e-6);
                }
                cell -= 1.2e-12 / farads;
                worst = worst.max((path.capture(0, 1.2, 0.8, 4.) - cell).abs());
            }
        }
    }
    println!("Worst acquisition error {worst:.4e} V");
    assert!(worst < 2e-8);
}

#[test]
fn every_hold_tracks_its_own_address_and_ignores_other_panel_controls() {
    let timing = Default::default();
    let hz = 100000.;
    let mut p = PANEL_DEFAULTS;
    p[CONTROL_PATH] = 1.;
    for i in ROUTES {
        p[i] = 0.;
    }
    p[LFO_RATE_HZ] = 0.05;
    p[PWM_SOURCE] = 0.;
    let mut board = Board::new(&p, hz, &timing, ScanCalibration::module());
    board.advance(&p, hz, &timing);
    for index in ROUTES {
        p[index] = MAXIMUM[index];
    }
    p[OUTPUT_LEVEL] = 0.123;
    board.edit(&p, hz, &timing);
    assert_eq!(board.settings[OUTPUT_LEVEL], 0.123);
    let old = board.held;
    for tick in 2..=512 {
        board.advance(&p, hz, &timing);
        for (slot, &before) in old.iter().enumerate() {
            assert_eq!(before != board.held[slot], tick >= (slot + 2) * 16);
        }
    }
    let expected = 5. * 255. / 256. * (1. - (-40f64 / 11.8).exp());
    println!("C40 first capture {:.6} V", board.held[6]);
    assert!((board.held[6] - expected).abs() < 1e-10);
    assert!(board.settings[CROSS_MODULATION] > 0. && board.settings[CROSS_MODULATION] < 0.5);
    p[PWM_SOURCE] = 1.;
    p[PULSE_WIDTH] = 0.1234;
    board.edit(&p, hz, &timing);
    for _ in 0..35000 {
        board.advance(&p, hz, &timing);
    }
    assert!((board.settings[PULSE_WIDTH] - 0.1234).abs() < 0.0012);
    assert_eq!(board.settings[PULSE_WIDTH_MODULATION], 1.);
    assert_eq!(board.settings[FILTER_CUTOFF], 1.);
}

#[test]
fn kcv_latches_all_sixteen_in_order_with_separate_footage_and_low_mode() {
    let mut voices = [Voice::default(); 8];
    let mut pitch = PitchScanner::default();
    let mut p = PANEL_DEFAULTS;
    p[CONTROL_PATH] = 1.;
    p[OSCILLATOR_ONE_OCTAVE] = 0.;
    p[OSCILLATOR_TWO_SEMITONES] = 0.;
    p[OSCILLATOR_TWO_LOW_RANGE] = 0.;
    pitch.advance(&mut voices, &p, 100000.);
    let start = voices[0].oscillators.held_pitch.unwrap()[0];
    for v in &mut voices {
        v.start(81, 1);
    }
    for tick in 2..=128 {
        pitch.advance(&mut voices, &p, 100000.);
        for (i, v) in voices.iter().enumerate() {
            for (core, held) in v.oscillators.held_pitch.unwrap().into_iter().enumerate() {
                let delta = if tick >= (2 * i + core + 1) * 8 {
                    // 4.75 V and 5.75 V round to codes 7782 and 9421.
                    (9421. - 7782.) * 10. / 16384. * (1. - (-64f64 / 5.94).exp())
                } else {
                    0.
                };
                assert!((held - start - delta).abs() < 1e-10);
            }
        }
    }
    p[OSCILLATOR_TWO_LOW_RANGE] = 1.;
    for _ in 0..512 {
        pitch.advance(&mut voices, &p, 100000.);
    }
    // The previous DAC setting contributes a small exponential tail.
    let low = OscillatorCalibration::default().converter_voltage(36, 0., 14);
    assert!((voices[7].oscillators.held_pitch.unwrap()[1] - low).abs() < 1e-11);
    p[CONTROL_PATH] = 0.;
    pitch.advance(&mut voices, &p, 100000.);
    assert!(voices.iter().all(|v| v.oscillators.held_pitch.is_none()));
}

#[test]
fn two_point_trim_precedes_both_dac_resolutions() {
    let trim = OscillatorCalibration::from_errors_cents(20., -30.).unwrap();
    for bits in [12, 14] {
        let step = 10. / (1 << bits) as f64;
        let mut worst = 0f64;
        for key in 24..=120 {
            let voltage = trim.converter_voltage(key, 0., bits);
            assert_eq!(voltage % step, 0.);
            let ideal = 1. + f64::from(key - 24) / 12.;
            worst = worst.max((trim.effective_pitch(voltage) - ideal).abs() * 1200.);
        }
        println!("{bits}-bit service example worst {worst:.6} cents");
        assert!(worst < 600. * step);
    }
}

#[test]
fn leakage_stays_on_one_pitch_hold_and_recovers_on_its_own_slot() {
    let mut rates = [0.; 16];
    rates[8] = 1000.; // Synthetic E1 input current, not a JP-8 measurement.
    let mut pitch = PitchScanner::new(
        ScanCalibration::pitch()
            .with_hold_leakage_pa(&rates)
            .unwrap(),
    );
    let mut voices = [Voice::default(); 8];
    let mut raw = PANEL_DEFAULTS;
    raw[CONTROL_PATH] = 1.;
    raw[OSCILLATOR_TWO_SEMITONES] = 0.;
    let reference = OscillatorCalibration::default().converter_voltage(69, 0., 14);
    let mut loss = [0.; 200];
    for entry in &mut loss {
        pitch.advance(&mut voices, &raw, 100000.);
        for (voice, pair) in voices.iter().enumerate() {
            for (core, voltage) in pair.oscillators.held_pitch.unwrap().into_iter().enumerate() {
                if 2 * voice + core == 8 {
                    *entry = reference - voltage;
                } else {
                    assert!((reference - voltage).abs() < 1e-12);
                }
            }
        }
    }
    let expected = 1e-9 * 1216e-6 / 33e-9;
    assert!((loss[70] - expected).abs() < 1e-12);
    assert!(loss[71].abs() < 1e-9);
    assert!((loss[72] - loss[71] - 1e-9 * 10e-6 / 33e-9).abs() < 1e-12);
    assert!((loss[198] - loss[71] - expected).abs() < 1e-12);
    assert!(loss[199].abs() < 1e-9);
}

#[test]
fn individual_hold_currents_require_the_matching_bank() {
    let profile = ScanCalibration::module();
    for invalid in [&[0.; 17][..], &[f64::NAN; 16], &[10001.; 23]] {
        assert!(profile.with_hold_leakage_pa(invalid).is_none());
    }
    let mut readings = [0.; 23];
    readings[22] = -500.;
    let profile = profile.with_hold_leakage_pa(&readings).unwrap();
    let board = Acquisition::new(profile, 32, 1000., 10e-9);
    assert!((board.loss_per_second[22] + 0.05).abs() < 1e-12);
    assert_eq!(board.loss_per_second[21], 0.);
    let pitch = Acquisition::new(profile, 16, 0., 33e-9);
    assert_eq!(pitch.loss_per_second, [0.; 23]);
}
