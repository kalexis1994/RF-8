use super::*;

// Use the actual IC29 output as the integration variable. The analytical
// implementation works on the other side of R166, at loaded TP6.
fn reference(mut voice: f64, mut bus: f64, amps: f64, seconds: f64) -> (f64, f64) {
    const STEPS: usize = 32768;
    let dt = seconds / STEPS as f64;
    let derivative = |v: f64| ((amps - v / 100e3) / 15e-12).clamp(-1e6, 1e6);
    let summer = |v: f64, y: f64| (-v / 70200. - y / 47000.) / 22e-12;
    for _ in 0..STEPS {
        let mid_voice = (voice + 0.5 * dt * derivative(voice)).clamp(-14., 14.);
        let mid_bus = bus + 0.5 * dt * summer(voice, bus);
        voice = (voice + dt * derivative(mid_voice)).clamp(-14., 14.);
        bus += dt * summer(mid_voice, mid_bus);
    }
    (voice * 68. / 70.2, bus)
}

#[test]
fn ic29_slew_rail_and_return_drive_the_summing_pole_in_order() {
    let mut worst = 0_f64;
    for rate in [8000., 44100., 48000., 96000., 384000.] {
        let rates = OutputRates::new(0.25 / rate);
        for (initial, microamps) in [
            (-1.5, 15.),
            (-14., 150.),
            (13., 300.),
            (14., 141.),
            (14., 0.),
            (0., 300.),
            (0., 10.),
        ] {
            for sign in [-1., 1.] {
                let start = initial * sign;
                let amps = microamps * sign * 1e-6;
                let mut path = Output {
                    tp6_volts: start * 68. / 70.2,
                    bus_volts: -start * 47. / 70.2,
                };
                let (tp6, bus) = reference(start, path.bus_volts, amps, rates.seconds);
                let actual = path.advance(amps, rates);
                worst = worst
                    .max((actual - bus).abs())
                    .max((path.tp6_volts - tp6).abs());
                assert!(path.tp6_volts.abs() <= 14. * 68. / 70.2 + 1e-10);
            }
        }
    }
    println!("IC29 plus IC1 worst endpoint error {worst:.4e} V");
    assert!(worst < 2e-6);
}

#[test]
fn ic29_tracks_the_slew_knee_and_retains_tp6_loading() {
    let mut path = Output::default();
    let mut ideal = Output::default();
    let dt = 0.5e-6;
    let rates = OutputRates::new(dt);
    for n in 1..=6 {
        path.advance(45e-6, rates);
        ideal.advance_linear(TP6_OHMS * 45e-6, rates);
        assert!((path.tp6_volts - n as f64 * 0.5 * 68. / 70.2).abs() < 1e-12);
    }
    println!(
        "IC29 45 uA at 3 us: TP6 {:.6} V vs linear {:.6} V, IC1 {:.6} V vs {:.6} V",
        path.tp6_volts, ideal.tp6_volts, path.bus_volts, ideal.bus_volts
    );
    assert!(path.bus_volts > ideal.bus_volts);
    for _ in 0..200 {
        path.advance(45e-6, rates);
    }
    assert!((path.tp6_volts - 4.5 * 68. / 70.2).abs() < 1e-12);
}
