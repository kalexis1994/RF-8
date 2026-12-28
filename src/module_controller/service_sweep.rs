//! Model predictions at the nominal 8-bit commands, before voice filtering.
//! The panel divider is a hypothesis about travel, not a firmware dump.
use super::*;
use crate::{PWM_SPAN, lfo::Controller, oscillator::scanned_pwm_movement};

fn panel_vibrato_code(position: f64) -> u8 {
    // Sheet 21, board C. VR3 linear 10k, R3 to ground and R2 loading its wiper.
    let upper = 10_000. * (1. - position);
    let lower = 10_000. * position + 560.;
    let loaded = 1. / (1. / lower + 1. / 4700.);
    (255. * loaded / (loaded + upper)).round() as u8
}

fn settled_sine_extrema() -> [f32; 2] {
    let mut raw = PANEL_DEFAULTS;
    raw[CONTROL_PATH] = 1.;
    raw[LFO_RATE_HZ] = 1.;
    raw[LFO_SHAPE] = 0.;
    let board = Board::new(&raw, 48000., &Default::default(), ScanCalibration::module());
    let mut controller = Controller::default();
    let mut range = [0f32; 2];
    for _ in 0..60000 {
        let sample = controller
            .advance(&board.settings, &board.rates.lfo, 0., 0.)
            .shared;
        range[0] = range[0].min(sample);
        range[1] = range[1].max(sample);
    }
    range
}

#[test]
fn predict_all_modulation_codes() {
    let profile = ScanCalibration::module();
    let [negative, positive] = settled_sine_extrema();
    assert!(negative < -1. && positive > 1.);
    let mut previous = 0.;
    println!(
        "prediction,code,dac_volts,manual_duty_pct,lfo_pwm_min_pct,lfo_pwm_max_pct,square_pitch_peak_cents"
    );
    for code in 0..=255u8 {
        let volts = 5. * f64::from(code) / 256.;
        let gain = profile.depth(PULSE_WIDTH_MODULATION, volts, 0.);
        let manual = 100. * (0.5 - PWM_SPAN * f64::from(gain));
        let duty = |input| 50. + 50. * f64::from(scanned_pwm_movement(input, gain));
        let low = duty(positive);
        let high = duty(negative);
        let pitch = 100. * f64::from(profile.depth(VIBRATO_DEPTH, volts, 0.));
        assert!(manual <= low + 1e-5 && low <= high && high <= 50.);
        assert!(pitch >= previous && pitch <= 1200.);
        previous = pitch;
        println!("prediction,{code},{volts:.8},{manual:.6},{low:.6},{high:.6},{pitch:.6}");
    }
    assert_eq!(previous, 1200.);
    assert_eq!(panel_vibrato_code(0.), 12);
    assert_eq!(panel_vibrato_code(1.), 255);
    for mark in 0..=10 {
        let code = panel_vibrato_code(f64::from(mark) / 10.);
        println!("panel estimate {mark}: {code}");
    }
}
