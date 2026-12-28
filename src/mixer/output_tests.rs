use super::output::OutputStage;

// Independent midpoint integration of the rate-limited differential equation.
// Half steps also approximate the mean across the entire observation window.
fn reference(mut voltage: f64, target: f64, seconds: f64) -> (f64, f64) {
    const STEPS: usize = 32768;
    let dt = seconds / STEPS as f64;
    let derivative = |v: f64| ((target - v) * 1e6).clamp(-13e6, 13e6);
    let mut total = 0.;
    for _ in 0..STEPS {
        let mid = (voltage + 0.5 * dt * derivative(voltage)).clamp(-13.5, 13.5);
        total += mid;
        voltage = (voltage + dt * derivative(mid)).clamp(-13.5, 13.5);
    }
    (voltage, total / STEPS as f64)
}

#[test]
fn output_tracks_slew_exponential_rail_contact_and_release() {
    let mut worst = 0_f64;
    for rate in [8000., 44100., 48000., 96000., 384000.] {
        let seconds = 1. / (4. * rate);
        let stage = OutputStage::new(seconds);
        for sign in [1., -1.] {
            for (start, target) in [
                (0., 10.),
                (0., 13.67903),
                (13.5, 13.67903),
                (-13.5, 13.5),
                (13.5, -4.),
                (-8., 50.),
                (10., 15.),
                (13.5, 0.),
            ] {
                let mut state = sign * start;
                let (end, mean) = reference(state, target * sign, seconds);
                let actual = stage.advance(&mut state, target * sign);
                worst = worst.max((end - state).abs()).max((mean - actual).abs());
                assert!(state.abs() <= 13.5 && actual.abs() <= 13.5 + 1e-12);
            }
        }
    }
    println!("IC24 maximum endpoint or mean difference {worst:.3e} V");
    assert!(worst < 2e-6);
}

#[test]
fn coincident_pulses_reach_the_rail_only_after_c43_charges() {
    let mut voltage = 0.;
    let transition = OutputStage::new(1. / 192000.);
    let mean = transition.advance(&mut voltage, 13.67903);
    println!("IC24 coincident pulses at 48 kHz first mean {mean:.6} V, endpoint {voltage:.6} V");
    assert_eq!(voltage, 13.5);
    assert!((11.0..11.1).contains(&mean));
    let release = transition.advance(&mut voltage, 0.);
    assert!((2.5..2.6).contains(&release));
    assert!(voltage < 0.08);
}
