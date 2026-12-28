use super::integrator::{Integrator, Tap};
use super::pitch::charging_current;

const RETURN_SECONDS: f64 = 0.77e-6;

#[test]
fn linearity_trim_reduces_period_error_at_service_frequencies() {
    for hz in [110.5, 221., 442., 884., 1768., 3536., 14000.] {
        let current = charging_current(hz);
        let rise_seconds = 1. / (hz * (1. + hz * RETURN_SECONDS));
        let expected = 1. / (rise_seconds + RETURN_SECONDS);
        let cents = 1200. * (expected / hz).log2();
        let untrimmed = -1200. * (1. + hz * RETURN_SECONDS).log2();
        println!("{hz} Hz: untrimmed {untrimmed:.5} ct, first-order trim {cents:.5} ct");
        assert!(cents.abs() < untrimmed.abs());
        for rate in [44100., 48000., 96000., 192000.] {
            let mut core = Integrator::default();
            let seconds = 1. / (4. * rate);
            let mut edges = 0.;
            let steps = (rate * 0.4) as usize;
            for _ in 0..steps {
                let sweep = core.advance_with_flyback(current, seconds, RETURN_SECONDS);
                edges += (sweep.start + sweep.cycles).floor();
            }
            let phase = core.advance_with_flyback(current, 0., RETURN_SECONDS).start;
            let measured = (edges + phase - expected * RETURN_SECONDS) / (seconds * steps as f64);
            assert!((measured - expected).abs() < 1e-6);
        }
    }
}

#[test]
fn a_return_keeps_its_voltage_and_time_across_pitch_changes() {
    let mut core = Integrator::default();
    let rise_seconds = 1. / (8000. * (1. + 8000. * RETURN_SECONDS));
    core.advance_with_flyback(
        charging_current(8000.),
        rise_seconds + RETURN_SECONDS * 0.25,
        RETURN_SECONDS,
    );
    let falling =
        core.advance_with_flyback(charging_current(400.), RETURN_SECONDS * 0.5, RETURN_SECONDS);
    assert!((falling.mean(Tap::Ramp) - 5.).abs() < 1e-9);
    let last = core.advance_with_flyback(
        charging_current(2000.),
        RETURN_SECONDS * 0.25,
        RETURN_SECONDS,
    );
    assert!((last.mean(Tap::Ramp) - 1.25).abs() < 1e-9);
}

// Independent reference in seconds. Each master edge starts a constant
// downward slope from the instantaneous voltage, including partial resets.
fn normalized_charge(elapsed: f64, rise: f64, mut next_edge: f64, period: f64) -> f64 {
    let mut bottom = 0.;
    loop {
        let time = elapsed.min(next_edge);
        let charge = if time < bottom {
            (bottom - time) / RETURN_SECONDS
        } else {
            let position = (time - bottom) % (rise + RETURN_SECONDS);
            if position < rise {
                position / rise
            } else {
                1. - (position - rise) / RETURN_SECONDS
            }
        };
        if time == elapsed {
            return charge;
        }
        bottom = time + charge * RETURN_SECONDS;
        next_edge += period;
    }
}

#[test]
fn integrated_flyback_matches_time_domain_quadrature() {
    let hz = 12000.;
    let current = charging_current(hz);
    let rise = 1. / (hz * (1. + hz * RETURN_SECONDS));
    let master_period = 50e-6;
    let edge = 37e-6;
    let mut worst = 0_f64;
    for (duration, sync) in [
        (rise + 0.3e-6, false),
        (3.9 * rise, false),
        (edge + 0.12e-6, true),
        (148e-6, true),
    ] {
        let mut master = Integrator::default();
        master.advance(charging_current(1. / master_period), master_period - edge);
        let trigger = master.advance(charging_current(1. / master_period), duration);
        for tap in [Tap::Ramp, Tap::Triangle, Tap::Pulse(0.17)] {
            let mut core = Integrator::default();
            let sweep = core.advance_with_flyback(current, duration, RETURN_SECONDS);
            let actual = if sync {
                core.synchronized_mean(sweep, trigger, tap)
            } else {
                sweep.mean(tap)
            };
            let charge = |time| {
                normalized_charge(
                    time,
                    rise,
                    if sync { edge } else { f64::INFINITY },
                    master_period,
                )
            };
            let samples = 131072;
            let reference = (0..samples)
                .map(|point| {
                    let volts = 10. * charge(duration * (point as f64 + 0.5) / samples as f64);
                    match tap {
                        Tap::Ramp => volts,
                        Tap::Triangle => 2. * (volts - 5.).abs(),
                        Tap::Pulse(_) if volts < 1.7 => 10.,
                        _ => 0.,
                    }
                })
                .sum::<f64>()
                / samples as f64;
            worst = worst.max((actual - reference).abs());
            let next = core.advance_with_flyback(current, 0., RETURN_SECONDS);
            assert!((next.flyback.charge(next.start).0 - charge(duration)).abs() < 1e-10);
        }
    }
    println!("Worst integrated flyback difference {worst:.8} V");
    assert!(worst < 0.0005);
}

#[test]
fn independent_bench_profiles_set_each_cores_rising_current() {
    use super::{Controls, OscillatorCalibration, OscillatorPair, PitchPath};
    use crate::parameters::*;
    let base = OscillatorCalibration::default();
    for (cents, micros) in [(f64::NAN, 1.), (101., 1.), (0., -1.), (0., f64::INFINITY)] {
        assert!(base.with_post_tune_response(cents, micros).is_none());
    }
    let controls = Controls {
        targets: [4.75; 2],
        first_tap: Tap::Ramp,
        second_tap: Tap::Ramp,
        synchronized: false,
        balance: 0.5,
    };
    let mut settings = FACTORY_PROGRAMS[0].1;
    settings[MASTER_TUNE_HZ] = 440.;
    settings[CROSS_MODULATION] = 0.;
    for override_us in [0., 0.9] {
        settings[FLYBACK_MICROSECONDS] = override_us;
        let path = PitchPath::new(&settings, 48000.);
        for voice in 0..8 {
            let mut pair = OscillatorPair::default();
            let residual = |index| (voice * 2 + index) as f64 - 7.5;
            let duration = |index| 0.5 + (voice * 2 + index) as f64 * 0.04;
            pair.calibration = std::array::from_fn(|index| {
                base.with_post_tune_response(residual(index), duration(index))
                    .unwrap()
            });
            pair.advance(&controls, &path);
            for (index, mut core) in [pair.master, pair.slave].into_iter().enumerate() {
                let hz = 440. * (residual(index) / 1200.).exp2();
                let micros = if override_us == 0. {
                    duration(index)
                } else {
                    f64::from(override_us)
                };
                let expected = hz * (1. + hz * micros * 1e-6) * path.substep_seconds;
                assert!((core.advance(0., 0.).start - expected).abs() < 1e-12);
            }
        }
    }
}
