use super::*;
use crate::{
    filter::{FilterCoefficients, Panel, VoiceFilter},
    parameters::*,
};

fn static_level(position: f32) -> Level {
    let mut controls = FACTORY_PROGRAMS[0].1;
    controls[VCA_LEVEL] = position;
    Controller::default().advance(&controls, ControllerRates::new(1. / 48000.), 0.)
}

// Service adjustment 18. Inject the 10 Vpp square specified at TP4 to
// isolate this test from oscillator pitch trims, sync and thermal drift.
fn service_swing(rate: f32, steep: bool, trim: f64) -> f64 {
    let mut controls = FACTORY_PROGRAMS[0].1;
    controls[FILTER_CUTOFF] = 1.;
    controls[HIGHPASS_CUTOFF] = 0.;
    controls[FILTER_SLOPE] = f32::from(steep);
    controls[RESONANCE] = 0.;
    controls[KEYBOARD_TRACKING] = 0.;
    let coefficients = FilterCoefficients::new(rate);
    let frame = Panel::default().advance(&controls, &coefficients, 0.);
    let mut filter = VoiceFilter::default();
    let mut amplifier = Amplifier {
        calibration: AmplifierCalibration::from_trims(trim, 0.5, 0.).unwrap(),
        ..Amplifier::default()
    };
    let level = static_level(1.);
    let seconds = 1. / (f64::from(rate) * SUBSTEPS as f64);
    let rates = OutputRates::new(seconds);
    let c2_hz = 442. * 2_f64.powf(-9. / 12.);
    let mut minimum = 0_f64;
    let mut maximum = 0_f64;
    for sample in 0..rate as usize / 4 {
        let input = std::array::from_fn(|index| {
            let phase = ((sample * SUBSTEPS + index) as f64 * seconds * c2_hz).fract();
            if phase < 0.5 { 1. } else { -1. }
        });
        let selected = filter.process(input, coefficients.circuit, frame, frame.cutoff_hz(60, 0.));
        amplifier.process(selected, 1., level, rates);
        if sample > rate as usize / 5 {
            minimum = minimum.min(amplifier.output.tp6_volts);
            maximum = maximum.max(amplifier.output.tp6_volts);
        }
    }
    maximum - minimum
}

#[test]
fn adjustment_18_reaches_three_volts_at_the_loaded_voice_output() {
    for rate in [44100., 48000., 96000., 192000.] {
        for steep in [false, true] {
            let swing = service_swing(rate, steep, NOMINAL_LEVEL_TRIM_OHMS);
            println!("TP6, {rate} Hz, steep {steep}, {swing:.5} Vpp");
            assert!((swing - 3.).abs() < 0.005);
        }
    }
    let high = service_swing(48000., true, 0.);
    let low = service_swing(48000., true, 47000.);
    println!("VR18 range {low:.5} to {high:.5} Vpp");
    assert!(high > 3. && low < 3.);
}

fn tp6_dc(profile: AmplifierCalibration, input: f64, envelope: f32, level: Level) -> f64 {
    let mut amplifier = Amplifier {
        calibration: profile,
        ..Amplifier::default()
    };
    for _ in 0..16 {
        amplifier.process(
            [input; SUBSTEPS],
            envelope,
            level,
            OutputRates::new(1. / 192000.),
        );
    }
    amplifier.output.tp6_volts
}

#[test]
fn adjustment_19_nulls_gate_feedthrough_with_the_source_grounded() {
    let level = static_level(1.);
    let excursion = |wiper| {
        let profile =
            AmplifierCalibration::from_trims(NOMINAL_LEVEL_TRIM_OHMS, wiper, 250.).unwrap();
        assert_eq!(tp6_dc(profile, 0., 0., level), 0.);
        tp6_dc(profile, 0., 1., level)
    };
    let mut low = 0.;
    let mut high = 1.;
    for _ in 0..32 {
        let center = (high + low) / 2.;
        if excursion(center) > 0. {
            low = center;
        } else {
            high = center;
        }
    }
    println!(
        "TP6 offset {:.3} mV, VR17 null at {low:.6}",
        excursion(0.5) * 1000.
    );
    assert!(excursion(0.5).abs() > 0.02);
    assert!(excursion(low).abs() < 1e-9);
    assert_eq!(tp6_dc(AmplifierCalibration::default(), 0., 1., level), 0.);
}

#[test]
fn envelope_and_level_control_independent_currents_and_reach_silence() {
    let profile = AmplifierCalibration::default();
    let full = tp6_dc(profile, 1., 1., static_level(1.));
    let mut prior = (0., 0.);
    for step in 0..=100 {
        let position = step as f32 / 100.;
        let level = tp6_dc(profile, 1., 1., static_level(position)) / full;
        let envelope = tp6_dc(profile, 1., position, static_level(1.)) / full;
        if step % 25 == 0 {
            println!("{step}% level {level:.5}, ENV2 {envelope:.5}");
        }
        assert!(level >= prior.0 && envelope >= prior.1);
        if step == 0 {
            assert_eq!((level, envelope), (0., 0.));
        }
        prior = (level, envelope);
    }
    for (trim, balance, offset) in [
        (-1., 0., 0.),
        (47001., 0., 0.),
        (0., 1.1, 0.),
        (0., 0.5, f64::NAN),
        (0., -0.1, 0.),
        (0., 1., 2001.),
    ] {
        assert!(AmplifierCalibration::from_trims(trim, balance, offset).is_none());
    }
}

#[test]
fn modulation_increases_at_each_switch_position_and_preserves_silence() {
    let mut parameters = FACTORY_PROGRAMS[0].1;
    let rates = ControllerRates::new(1. / 48000.);
    let mut last = 0.;
    for switch in 0..=3 {
        let mut controller = Controller::default();
        parameters[VCA_LFO_MODULATION] = switch as f32;
        let mut plateau = |phase| {
            let mut level = Level::default();
            for _ in 0..256 {
                level = controller.advance(&parameters, rates, phase);
            }
            level
        };
        let maximum = plateau(1.);
        let minimum = plateau(-1.);
        let depth = (maximum.0 - minimum.0) / (maximum.0 + minimum.0);
        println!("VCA MOD {switch}, depth {:.4}%", 100. * depth);
        if switch == 0 {
            assert_eq!(depth, 0.);
        } else {
            assert!(depth > last && depth < 1.);
        }
        assert_eq!(tp6_dc(AmplifierCalibration::default(), 1., 0., maximum), 0.);
        last = depth;
    }
}
