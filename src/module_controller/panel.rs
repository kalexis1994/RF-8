//! IC29, IC30, IC28 in channel order. IC29 pin 13 has no hold capacitor.
use crate::envelope::loaded_wiper;
use crate::parameters::*;

pub(super) const ROUTES: [usize; 23] = [
    VIBRATO_DEPTH,
    PITCH_ENVELOPE_DEPTH,
    PULSE_WIDTH_MODULATION,
    CROSS_MODULATION,
    OSCILLATOR_TWO_CENTS,
    OSCILLATOR_MIX,
    FILTER_CUTOFF,
    RESONANCE,
    FILTER_ENVELOPE_DEPTH,
    ENVELOPE_ONE_SUSTAIN,
    ENVELOPE_TWO_SUSTAIN,
    LFO_RATE_HZ,
    LFO_DELAY_SECONDS,
    HIGHPASS_CUTOFF,
    FILTER_LFO_DEPTH,
    KEYBOARD_TRACKING,
    VCA_LEVEL,
    ENVELOPE_ONE_ATTACK,
    ENVELOPE_ONE_DECAY,
    ENVELOPE_ONE_RELEASE,
    ENVELOPE_TWO_ATTACK,
    ENVELOPE_TWO_DECAY,
    ENVELOPE_TWO_RELEASE,
];

pub(super) fn destination(route: usize, settings: &Parameters) -> usize {
    if route == PULSE_WIDTH_MODULATION && settings[PWM_SOURCE] == 1. {
        PULSE_WIDTH
    } else {
        route
    }
}

// Encore JP8MK p. 22, modcon RAM offsets 02, 03 and 06.
// Treat the documented lower limits as estimated dead zones. The tape also
// contains literal zero commands, which must discharge the selected hold.
fn code_bounds(index: usize) -> (f64, f64) {
    match index {
        VIBRATO_DEPTH => (13., 255.),
        PITCH_ENVELOPE_DEPTH => (14., 255.),
        OSCILLATOR_TWO_CENTS => (5., 250.),
        _ => (0., 255.),
    }
}

fn position(index: usize, value: f64) -> f64 {
    match index {
        PITCH_ENVELOPE_DEPTH | FILTER_ENVELOPE_DEPTH => value.abs(),
        OSCILLATOR_TWO_CENTS => (123. + if value < 0. { 123. } else { 122. } * value / 50.) / 245.,
        LFO_RATE_HZ => (value / 0.05).ln() / 800_f64.ln(),
        ENVELOPE_ONE_ATTACK | ENVELOPE_ONE_DECAY | ENVELOPE_ONE_RELEASE | ENVELOPE_TWO_ATTACK
        | ENVELOPE_TWO_DECAY | ENVELOPE_TWO_RELEASE => loaded_wiper(value),
        _ => value / f64::from(MAXIMUM[index]),
    }
}

pub(super) fn dac_volts(index: usize, value: f32) -> f64 {
    let (low, high) = code_bounds(index);
    let travel = position(index, value.into()).clamp(0., 1.);
    let steps = (travel * (high - low)).round();
    if steps == 0. && matches!(index, VIBRATO_DEPTH | PITCH_ENVELOPE_DEPTH) {
        return 0.;
    }
    let code = low + steps;
    5. * code / 256.
}

pub(super) fn decode(index: usize, volts: f64, setting: f32) -> f32 {
    let (low, high) = code_bounds(index);
    let code = (volts * 256. / 5.).clamp(low, high);
    let ratio = (code - low) / (high - low);
    let value = match index {
        PITCH_ENVELOPE_DEPTH | FILTER_ENVELOPE_DEPTH => ratio.copysign(setting.into()),
        OSCILLATOR_TWO_CENTS => {
            let offset = code - 128.;
            50. * offset / if offset < 0. { 123. } else { 122. }
        }
        LFO_RATE_HZ => 0.05 * 800_f64.powf(ratio),
        ENVELOPE_ONE_ATTACK | ENVELOPE_ONE_DECAY | ENVELOPE_ONE_RELEASE | ENVELOPE_TWO_ATTACK
        | ENVELOPE_TWO_DECAY | ENVELOPE_TWO_RELEASE => {
            // Invert the loaded 10k track to reuse the calibrated timing curves.
            let b = 1.47 - ratio;
            0.94 * ratio / (b + (b * b - 1.88 * ratio * (1. - ratio)).sqrt())
        }
        _ => ratio * f64::from(MAXIMUM[index]),
    };
    (value as f32).clamp(MINIMUM[index], MAXIMUM[index])
}
