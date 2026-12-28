use super::*;
use crate::{Rf8Processor, parameters::*};
use rackforge_plugin_sdk::Processor;

#[test]
fn two_input_peaks_recover_an_independent_ic28_transfer() {
    let base = AmplifierCalibration::default();
    // Synthetic bench. Hold LM39 at 8 V and TP7 at 10 V, then check
    // independent input levels with a different gm and current ceiling.
    let expected = |volts: f64| 6.4 * (volts * 470. / 100470. / 0.047).tanh();
    let profile = base
        .with_ic28_peaks(8., 2., expected(2.), expected(4.))
        .unwrap();
    let mut voice = Amplifier {
        calibration: profile,
        ..Amplifier::default()
    };
    for volts in [-4., -1., 0., 1.5, 2., 3., 4., 5.] {
        for _ in 0..12 {
            voice.process(
                [volts / OUTPUT_VOLTS_PER_UNIT; SUBSTEPS],
                1.,
                Level::from_lm39(8.),
                OutputRates::new(1. / 192000.),
            );
        }
        assert!((voice.output.tp6_volts - expected(volts)).abs() < 1e-8);
    }
    for (reference, input, first, second) in [
        (0., 1., 1., 1.5),
        (8., f64::NAN, 1., 1.5),
        (8., 1., 0., 1.),
        (8., 1., 1., 1.),
        (8., 1., 1., 2.),
        (8., 1., 1., 2.1),
        (8., 1., 1., f64::INFINITY),
        (8., 1., 0.01, 0.0199),
    ] {
        assert!(
            base.with_ic28_peaks(reference, input, first, second)
                .is_none()
        );
    }
}

#[test]
fn pin_current_mismatch_is_an_offset_at_the_input_resistors() {
    let device = |positive, negative| {
        AmplifierCalibration::from_device(NOMINAL_LEVEL_TRIM_OHMS, 0.5, 0., positive, negative)
    };
    let matched = device(150., 150.).unwrap().offset_volts;
    let mismatch = device(150., 160.).unwrap().offset_volts;
    assert!(matched.abs() < 1e-8);
    assert!((mismatch - matched - 4.7e-6).abs() < 1e-14);
    assert!(device(f64::NAN, 0.).is_none());
    assert!(device(0., 1001.).is_none());
}

#[test]
fn measured_control_sweeps_belong_to_the_two_physical_boards() {
    let upper = AmplifierControllerCalibration::default();
    let mut sweep = [0., 0.5, 1., 2., 3., 4., 5., 6., 7.];
    let lower = upper.with_lm39_sweep(sweep).unwrap();
    for invalid in [-0.1, 5., f64::NAN] {
        sweep[1] = invalid;
        assert!(upper.with_lm39_sweep(sweep).is_none());
    }
    assert!(upper.with_lm39_sweep([0.; 9]).is_none());
    assert!(AmplifierControllerCalibration::from_tremolo_network(0., 5.).is_none());
    assert!(AmplifierControllerCalibration::from_tremolo_network(330., f64::NAN).is_none());
    let mut processor = Rf8Processor::default();
    processor.set_amplifier_controllers([upper, lower]);
    assert!(processor.prepare(48000., 1024, 0, 1));
    assert!(processor.load_preset("ember"));
    let mut parameters = FACTORY_PROGRAMS[0].1;
    parameters[VCA_LEVEL] = 0.5625;
    let [first, second] = processor
        .performance
        .amplifier
        .each_mut()
        .map(|controller| {
            controller
                .advance(&parameters, ControllerRates::new(1. / 48000.), 0.)
                .0
        });
    assert_ne!(first, second);
    assert_eq!(second, Level::from_lm39(3.5).0);
    processor.reset();
    assert_eq!(processor.performance.amplifier[1].calibration, lower);
}

#[test]
fn uncertain_input_shunt_changes_depth_without_changing_off_gain() {
    let mut controls = FACTORY_PROGRAMS[0].1;
    let rates = ControllerRates::new(1. / 48000.);
    let mut previous = [0.; 3];
    let mut baseline = None;
    for ohms in [330., 680., 1000.] {
        let mut controller = Controller::default();
        controller.calibration =
            AmplifierControllerCalibration::from_tremolo_network(ohms, 5.).unwrap();
        controls[VCA_LFO_MODULATION] = 0.;
        let gain = controller.advance(&controls, rates, 0.).0;
        assert_eq!(gain, *baseline.get_or_insert(gain));
        let mut depths = [0.; 3];
        for (index, depth) in depths.iter_mut().enumerate() {
            controls[VCA_LFO_MODULATION] = (index + 1) as f32;
            let [high, low] = [1., -1.].map(|phase| {
                for _ in 0..255 {
                    controller.advance(&controls, rates, phase);
                }
                controller.advance(&controls, rates, phase).0
            });
            *depth = 100. * (high - low) / (high + low);
            assert!(*depth > previous[index]);
        }
        println!("R110 {ohms} ohms, depth percent {depths:.4?}");
        previous = depths;
    }
}
