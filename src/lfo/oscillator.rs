//! IC8 integrator, IC7 Schmitt trigger and the waveform paths into IC5.
//! Source voltages below use the polarity after the two inverting stages.
use super::{
    LfoCalibration, SINE_VOLTS,
    calibration::{OPEN_FRACTION, SAW_GAIN, TRIP_FRACTION},
    lookup,
};
use crate::bipolar::{THERMAL_PAIR_VOLTS, pair_current};

// Infer comparator swing from 10 Vpp through R53, R46, R47 and R48.
const SQUARE_LOAD_KOHMS: f64 = 10. * 47. / (10. + 47.);
const COMPARATOR_VOLTS: f64 = 5. * 47. / 100. * (39. + SQUARE_LOAD_KOHMS) / SQUARE_LOAD_KOHMS;
pub(super) const TRIP_VOLTS: f64 = COMPARATOR_VOLTS * TRIP_FRACTION;
const NOMINAL_FARADS: f64 = 47e-9;

// TR6 has its emitter at -15 V. The falling comparator edge pulls
// its base below the conduction threshold until C7 recovers through
// R41 and R40. Ideal clamp, no storage or reverse junction current.
pub(super) fn gate_aperture_seconds() -> f64 {
    let base_magnitude = 15. - 0.6;
    let initial = (base_magnitude + 2. * COMPARATOR_VOLTS) * 1e6 / 1.56e6;
    470e-12 * 1.56e6 * (initial / base_magnitude).ln()
}

pub(super) fn charging_current(bias_amps: f64) -> f64 {
    bias_amps * pair_current(COMPARATOR_VOLTS / 48. / THERMAL_PAIR_VOLTS)
}

pub(super) fn bias_per_hz() -> f64 {
    // VR3 sets the IC8 bias. R66 and R67 divide the comparator drive.
    let steering = charging_current(1.);
    4. * TRIP_VOLTS * NOMINAL_FARADS / steering
}

#[derive(Default)]
pub(super) struct Oscillator {
    pub(super) triangle_volts: f64,
    pub(super) falling: bool,
    pub(super) hold_volts: f64,
    aperture_left: f64,
    send_volts: f64,
}

pub(super) fn saw_volts(triangle: f64, falling: bool, trim: LfoCalibration) -> f64 {
    // TR9 grounds the non-inverting input on the positive comparator half.
    let injection = trim.saw_injection;
    if falling {
        let gain = OPEN_FRACTION * (1. + SAW_GAIN + injection) - SAW_GAIN;
        gain * triangle + injection * COMPARATOR_VOLTS
    } else {
        -SAW_GAIN * triangle - injection * COMPARATOR_VOLTS
    }
}

impl Oscillator {
    fn segment(
        &mut self,
        offset: f64,
        seconds: f64,
        speed: f64,
        controls: &super::Controls,
        full_step: Option<f64>,
    ) {
        let slope = if self.falling { -speed } else { speed };
        let middle = self.triangle_volts + 0.5 * slope * seconds;
        self.triangle_volts += slope * seconds;

        // TR7 and C4 track during the edge pulse, even with another tap selected.
        let tracking = seconds.min(self.aperture_left);
        if tracking > 0. {
            controls.noise.track(offset, tracking, |volts, duration| {
                let acquired = -(-duration / controls.trim.acquisition_seconds).exp_m1();
                self.hold_volts += acquired * (volts - self.hold_volts);
            });
            self.aperture_left -= tracking;
        }
        if controls.trim.leakage_volts_per_second != 0. {
            let drift = (seconds - tracking) * controls.trim.leakage_volts_per_second;
            self.hold_volts = (self.hold_volts + drift).clamp(-15., 15.);
        }
        let target = match controls.waveform {
            1 => saw_volts(middle, self.falling, controls.trim) * 100. / 94.,
            2 => {
                if self.falling {
                    -5.
                } else {
                    5.
                }
            }
            3 => self.hold_volts.clamp(-5., 10.) * 100. / (47. + 2.2),
            _ => middle.signum() * lookup(&SINE_VOLTS, middle.abs() * 1024. / 5.),
        };
        let step = full_step.unwrap_or_else(|| -(-seconds / super::SEND_TAU).exp_m1());
        self.send_volts +=
            step * (target.clamp(-COMPARATOR_VOLTS, COMPARATOR_VOLTS) - self.send_volts);
    }

    pub(super) fn advance(
        &mut self,
        rates: &super::Rates,
        speed: f64,
        controls: &super::Controls,
    ) -> f64 {
        let distance = TRIP_VOLTS
            - if self.falling {
                -self.triangle_volts
            } else {
                self.triangle_volts
            };
        // Even 120 Hz at 8 kHz cannot cross two thresholds per frame.
        if speed * rates.seconds >= distance {
            let before = (distance / speed).clamp(0., rates.seconds);
            self.segment(0., before, speed, controls, None);
            self.triangle_volts = if self.falling {
                -TRIP_VOLTS
            } else {
                TRIP_VOLTS
            };
            self.falling = !self.falling;
            if self.falling {
                self.aperture_left = controls.trim.aperture_seconds;
            }
            self.segment(before, rates.seconds - before, speed, controls, None);
        } else {
            self.segment(0., rates.seconds, speed, controls, Some(rates.send_step));
        }
        self.send_volts
    }
}
