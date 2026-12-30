use super::tests::settings;
use super::{Coefficients, MixerCalibration, Port, SUBSTEPS, SelectorSample, SourceMixer};
use crate::bipolar::THERMAL_PAIR_VOLTS;

#[test]
fn saw_currents_match_time_domain_integration_including_partial_resets() {
    // Split the instantaneous master edge exactly at 2 us in every window.
    const SAMPLES: usize = 6 * 5 * 43 * 512;
    let mut worst = 0_f64;
    let mut previous = 0_f64;
    for channel in 0..2 {
        let load = if channel == 0 {
            100470.
        } else {
            1. / (1. / 100470. + 1. / 100330.)
        };
        let attenuation = (470. / 100470.) * load / (load + 10125.);
        for bias in [-0.005, 0., 250e-6, 0.005] {
            let transfer = Port::select(channel, 1).transfer(bias);
            let current = |volts| f64::tanh((volts * attenuation + bias) / THERMAL_PAIR_VOLTS);
            // At 10 kHz nominal the linearity trim shortens the rise by ~0.76 us.
            let rise = 100e-6 / 1.0077;
            let flyback = 0.77e-6;
            for (start, seconds, sync) in [
                (0.35 * rise, 4e-6, false),
                (0.35 * rise, 6e-6, false),
                (rise - 2e-6, 5e-6, false),
                (rise + 0.1e-6, 0.24e-6, false),
                (0.75 * rise, 2.15e-6, true),
                (0.75 * rise, 5e-6, true),
            ] {
                let sample = SelectorSample::ramp_window(start, seconds, sync);
                let mean = transfer.current_fraction(&sample, channel);
                let expected = (0..SAMPLES)
                    .map(|point| {
                        let t = seconds * (point as f64 + 0.5) / SAMPLES as f64;
                        let charge = if channel == 0 {
                            ((998e-6 + t) / 1e-3).fract()
                        } else if sync && t >= 2e-6 {
                            let reset_end = 2e-6 + (start + 2e-6) / rise * flyback;
                            if t < reset_end {
                                (reset_end - t) / flyback
                            } else {
                                (t - reset_end) / rise
                            }
                        } else {
                            let elapsed = (start + t) % (rise + flyback);
                            if elapsed < rise {
                                elapsed / rise
                            } else {
                                1. - (elapsed - rise) / flyback
                            }
                        };
                        current(10. * charge)
                    })
                    .sum::<f64>()
                    / SAMPLES as f64;
                worst = worst.max((mean - expected).abs());
                previous = previous.max((current(sample.volts[channel]) - expected).abs());
            }
        }
    }
    println!("Normalized BA662 worst error {worst:.4e}, mean-voltage method {previous:.5}");
    assert!(worst < 1e-7 && previous > 0.04);
}

#[test]
fn input_offsets_change_dc_and_pulse_swing_at_the_service_trim() {
    let coefficients = Coefficients::new(&settings(0., 0., 2.), 48000.);
    let levels = coefficients.advance(&mut Default::default())[0];
    for offset in [30., 250., -250.] {
        let mut mixer = SourceMixer {
            calibration: MixerCalibration::default()
                .with_offsets_microvolts(offset, 0.)
                .unwrap(),
            ..Default::default()
        };
        let [low, high] = [0., 10.].map(|volts| {
            for _ in 0..3 {
                mixer.tp4_volts(
                    [SelectorSample::held([volts, 0.]); SUBSTEPS],
                    levels,
                    &coefficients,
                );
            }
            mixer.feedback_volts
        });
        let swing = high - low;
        println!("IC8 {offset} uV, TP4 low {low:.6} V, pulse {swing:.6} Vpp");
        assert!(low * offset > 0. && (10. - swing) * offset > 0.);
        assert!((low.abs() - offset.abs() * 0.000275).abs() < 0.001);
    }
}

#[test]
fn initial_bias_matches_integrated_ota_current_instead_of_current_at_mean_voltage() {
    for (channel, waveform) in [(0, 0), (0, 1), (1, 1), (0, 2), (1, 2), (0, 3)] {
        for offset in [-0.002, 0., 0.001] {
            let transfer = Port::select(channel, waveform).transfer(offset);
            let duty = if waveform == 3 { 0.5 } else { 0.25 };
            let mut mean = 0.;
            for index in 0..1024 {
                let phase = (index as f64 + 0.5) / 1024.;
                let volts = match waveform {
                    0 => (phase - 0.5).abs() * 20.,
                    1 => 10. * phase,
                    _ if phase < duty => 10.,
                    _ => 0.,
                };
                let sample = SelectorSample::held([volts; 2]);
                mean += transfer.current_fraction(&sample, channel) / 1024.;
            }
            assert!((mean - transfer.cycle_mean(channel, duty)).abs() < 1e-6);
        }
    }
}
