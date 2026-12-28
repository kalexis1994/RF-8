use super::*;
use std::f64::consts::TAU;

fn settings() -> Parameters {
    let mut p = FACTORY_PROGRAMS[0].1;
    p[OUTPUT_LEVEL] = 1.;
    p
}

#[test]
fn volume_satisfies_loaded_track_and_common_node_current_balance() {
    let mut previous = -1.;
    for index in 0..=100 {
        let travel = index as f64 / 100.;
        let Volume { top, wiper } = Volume::new(travel);
        let feed = (1. - top) / 15e3;
        let track_current = feed - top / 68e3;
        let return_current = track_current - 2. * wiper / 68e3;
        assert!((top - wiper - track_current * 50e3 * (1. - travel)).abs() < 1e-12);
        assert!((wiper - return_current * 50e3 * travel).abs() < 1e-12);
        assert!(wiper > previous);
        previous = wiper;
        if index % 25 == 0 {
            println!("VR1 {index}% top {top:.6}, wiper {wiper:.6}");
        }
    }
}

#[test]
fn whole_routing_and_pads_match_the_three_line_ladders() {
    let mut p = settings();
    for load in [1., 10., 100.] {
        p[LINE_LOAD_KOHMS] = load;
        let [direct, padded] = [0., 1.].map(|pad| {
            p[LINE_PAD] = pad;
            let circuit = Circuit::new(&p, 48000.);
            let measure = |input| {
                let mut board = Board::default();
                for _ in 0..64 {
                    board.connector_volts(input, &circuit);
                }
                board.connector_volts(input, &circuit)
            };
            let one = measure([-1., 0.]);
            assert_eq!(one, measure([0., -1.]));
            assert_eq!([0.; 4], measure([1., -1.]));
            let two = measure([-1., -1.]);
            assert!((two[0] - 2. * one[0]).abs() < 1e-10);
            assert!((two[1] - one[0]).abs() < 1e-10);
            one
        });
        for i in 0..2 {
            assert!((direct[i] / padded[i] - 9.2).abs() < 1e-10);
        }
        assert_eq!(direct[2..], padded[2..]);
        // Both switch positions have a 1k || 9.2k source resistance.
        let resistance = 9.2 / 10.2;
        let expected = resistance * load as f64 / (load as f64 + resistance);
        assert!((expected - line_divider(1e3 * load as f64, false)).abs() < 1e-12);
        println!("Line {load} kohm, Mix {direct:.6?} padded {padded:.6?}");
    }
}

#[test]
fn differential_pair_rejects_dc_and_tracks_the_loaded_corner() {
    for load in [600., 10000., 100000.] {
        let mut p = settings();
        p[XLR_LOAD_OHMS] = load;
        let tau = (load as f64 + 660.) * 23.5e-6;
        println!("XLR {load} ohm corner {:.5} Hz", 1. / (TAU * tau));
        for rate in [8000., 44100., 48000., 96000., 384000.] {
            let circuit = Circuit::new(&p, rate);
            let mut board = Board::default();
            let mut read = || board.connector_volts([-1., 0.], &circuit)[2];
            for _ in 0..128 {
                read();
            }
            let initial = read();
            let samples = (rate as usize * SUBSTEPS) / 100;
            for _ in 1..samples {
                read();
            }
            let decay = read() / initial;
            assert!((decay - (-0.01 / tau).exp()).abs() < 1e-10);
        }
    }
    let mut board = Board::default();
    let circuit = Circuit::new(&settings(), 8000.);
    for _ in 0..32000 {
        board.connector_volts([-1., 0.], &circuit);
    }
    let [mix, line, balanced, phones] = board.connector_volts([-1., 0.], &circuit);
    assert!(balanced.abs() < 1e-11);
    assert!(mix > line && line > phones && phones > 0.);
}

#[test]
fn phones_use_the_top_of_vr1_and_both_ear_loads() {
    let mut p = settings();
    for ear in [8., 32., 600.] {
        p[PHONES_LOAD_OHMS] = ear;
        let outputs = [0., 1., 2.].map(|level| {
            p[PHONES_LEVEL] = level;
            p[OUTPUT_LEVEL] = 0.;
            let circuit = Circuit::new(&p, 44100.);
            let mut board = Board::default();
            let mut output = [0.; 4];
            for _ in 0..100 {
                output = board.connector_volts([-1., -1.], &circuit);
            }
            assert_eq!(output[..3], [0.; 3]);
            assert_eq!(circuit.monitor_gain, 0.);
            let series = [267., 94., 47.][level as usize];
            let current = output[3] / ear as f64;
            let source = current * (2. * series + 47. + ear as f64);
            assert!((source - 2. * 47. / 68. * circuit.loads.volume.top).abs() < 1e-10);
            output[3]
        });
        println!("Phones {ear} ohm L/M/H {outputs:.6?} V");
        assert!(outputs[0] < outputs[1] && outputs[1] < outputs[2]);
    }
}

#[test]
fn bus_and_driver_limits_apply_at_their_own_nodes() {
    let mut summer = Summer::default();
    for i in 1..=15 {
        assert_eq!(summer.advance(20., 1.), (i as f64).min(13.));
    }
    assert_eq!(summer.advance(-20., 1.), 12.);
    let mut driver = Response::default();
    let pole = Pole::new(1e-6, 1.496e-6);
    for i in 1..=10 {
        assert_eq!(
            driver.drive(100., &pole, 3., 13.5),
            (i as f64 * 3.).min(13.5)
        );
    }
    let mut p = settings();
    p[PHONES_LEVEL] = 2.;
    let mut board = Board::default();
    let circuit = Circuit::new(&p, 384000.);
    for _ in 0..300 {
        board.connector_volts([-30.; 2], &circuit);
    }
    let phones = board.connector_volts([-30.; 2], &circuit)[3];
    assert!((2. * phones / 8. - 0.070).abs() < 1e-12);
}
