use super::*;
use serde_json::Value;
use std::collections::HashSet;

#[test]
fn all_synthesis_controls_match_the_schema_once() {
    let schema: Value =
        serde_json::from_str(include_str!("../../package/metadata/parameters.json")).unwrap();
    let html = faceplate();
    let ids: HashSet<_> = schema["parameters"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| {
            matches!(
                p["page"].as_str(),
                Some("filter" | "env1" | "env2" | "motion" | "osc")
            ) && !matches!(
                p["id"].as_str(),
                Some(
                    "vcf-calibration"
                        | "vcf-spread"
                        | "low-base-hz"
                        | "master-tune-hz"
                        | "thermal-rise-celsius"
                        | "tuning-spread-cents"
                        | "flyback-microseconds"
                        | "noise-board"
                        | "lower-noise-board"
                        | "mixer-board"
                        | "control-path"
                )
            )
        })
        .map(|p| p["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids.len(), 39);
    for id in ids {
        assert_eq!(html.matches(&format!("data-control=\"{id}\"")).count(), 1);
    }
    let html = html.split("strip performance").next().unwrap();
    assert_eq!(html.matches("data-control=").count(), 39);
    assert_eq!(html.matches("role=\"switch\"").count(), 6);
}
#[test]
fn travel_and_hit_testing_agree() {
    for stepped in [false, true] {
        for index in 0..=120 {
            let value = index as f64 / 120.;
            assert!((travel_fraction(actuator_y(value, stepped), stepped) - value).abs() < 1e-10);
        }
        assert_eq!(travel_fraction(-1., stepped), 1.);
        assert_eq!(travel_fraction(300., stepped), 0.);
    }
}
#[test]
fn legends_preserve_special_ranges() {
    assert_eq!(readout("filter-envelope-depth", -0.5), "-5.0");
    assert_eq!(readout("keyboard-tracking", 1.2), "120%");
    assert_eq!(readout("stereo-echo", 0.), "Off");
    assert_eq!(readout("stereo-echo", 0.36), "36%");
    assert_eq!(readout("stereo-width", 0.), "Original");
    assert_eq!(readout("stereo-width", 0.62), "62%");
    assert_eq!(readout("filter-slope", 1.), "−24dB/OCT");
    assert_eq!(readout("envelope-one-polarity", 0.), "Normal");
    assert_eq!(display_segments(8), 127);
    assert_eq!(display_segments(10), 64);
    assert_eq!(
        [11, 12, 13, 14].map(display_segments),
        [0x77, 0x7c, 0x39, 0x5e]
    );
}

#[test]
fn transfer_curves_restore_sheet_positions() {
    for i in 0..=100 {
        let position = f64::from(i) / 100.;
        for (id, value, min, max, step) in [
            (
                "lfo-rate-hz",
                0.05 * 800_f64.powf(position),
                0.05,
                40.,
                0.05,
            ),
            ("vibrato-depth", 12. * position.powi(3), 0., 12., 0.01),
            ("oscillator-two-cents", 100. * position - 50., -50., 50., 1.),
        ] {
            let restored = travel::physical_position(id, value, min, max);
            assert!((restored - position).abs() < 1e-10);
            assert!(
                (travel::panel_value(id, restored, min, max, step) - value).abs()
                    <= step / 2. + 1e-9
            );
        }
    }
}

#[test]
fn manual_pwm_inverts_the_same_dac_as_factory_translation() {
    for code in 0..=255 {
        let fraction = f64::from(code) / 255.;
        let width = modulation_depth::manual_width(fraction);
        let restored = travel::physical_position("pulse-width", width, 0., 1.);
        assert!((modulation_depth::manual_width(restored) - width).abs() < 1e-10);
        let selected = travel::panel_value("pulse-width", fraction, 0., 1., 0.001);
        assert!((selected - width).abs() <= 0.000501);
    }
    assert_eq!(travel::physical_position("pulse-width", 0.8, 0., 1.), 0.);
}

#[test]
fn switch_positions_and_rotary_detents_follow_the_printed_panel() {
    for (id, labels) in [
        ("pitch-modulation-target", ["VCO-1", "BOTH", "VCO-2"]),
        ("pwm-source", ["LFO", "MANUAL", "ENV-1"]),
        ("filter-slope", ["−12dB/OCT", "−18dB/OCT", "−24dB/OCT"]),
    ] {
        let Hardware::ThreeWay(choice) = lookup(id).unwrap().hardware else {
            panic!()
        };
        for ((_, value), label) in choice.positions().into_iter().zip(labels) {
            assert_eq!(readout(id, f64::from(value)), label);
        }
    }
    assert_eq!(readout("pitch-modulation-target", 0.), "BOTH");
    assert_eq!(readout("oscillator-one-octave", -1.), "16′");
    assert_eq!(readout("oscillator-one-octave", 2.), "2′");
    assert_eq!(readout("oscillator-two-waveform", 3.), "NOISE");
    for index in 0..4 {
        let degrees = rotary::dial_degrees("oscillator-one-waveform", f64::from(index) / 3.);
        assert!((degrees - (-60. + 40. * f64::from(index))).abs() < 1e-8);
    }
    assert_eq!(rotary::dial_degrees("oscillator-mix", 0.5), 0.);
}

#[test]
fn manual_arrow_keys_advance_past_plateaus_in_both_directions() {
    let width = |position| travel::panel_value("pulse-width", position, 0., 1., 0.001);
    let mut position = 0.;
    for direction in [1_i16, -1] {
        let mut steps = 0;
        loop {
            let code = (position * 255_f64).round() as u8;
            let next = i16::from(code) + direction;
            if !(0..=255).contains(&next) {
                break;
            }
            let value = width(travel::manual_key_position(code, next as u8, 0.001));
            assert!((width(position) - value) * f64::from(direction) > 0.);
            position = travel::physical_position("pulse-width", value, 0., 1.);
            steps += 1;
            assert!(steps <= 255);
        }
        assert!(steps > 180);
    }
    assert_eq!(position, 0.);
}

#[test]
fn performance_controls_have_unique_host_bindings_and_centered_tuning() {
    let schema: Value =
        serde_json::from_str(include_str!("../../package/metadata/parameters.json")).unwrap();
    let html = faceplate();
    let strip = html.split_once("strip performance").unwrap().1;
    let mut count = 0;
    for parameter in schema["parameters"].as_array().unwrap() {
        let id = parameter["id"].as_str().unwrap();
        let hits = strip.matches(&format!("data-control=\"{id}\"")).count();
        assert!(hits <= 1);
        count += hits;
    }
    assert_eq!(count, 33);
    let master = strip.split("</section>").next().unwrap();
    assert!(master.contains("data-control=\"computune\""));
    assert!(master.contains("data-control=\"tuning-progress\""));
    let assignment = strip
        .split("data-control=\"assign-mode\"")
        .nth(1)
        .unwrap()
        .split("class=\"hold\"")
        .next()
        .unwrap();
    assert_eq!(assignment.matches("<button ").count(), 4);
    for mode in 0..=3 {
        assert!(assignment.contains(&format!("value=\"{mode}\"")));
    }
    assert_eq!(strip.matches("data-key=").count(), 61);
    assert_eq!(keyboard::split_note(60), "C4");
    assert_eq!(readout("portamento-mode", 2.), "UPPER ONLY");
    assert_eq!(readout("part-balance", 0.5), "Center");
    assert_eq!(strip.matches("data-control=").count(), count);
    assert_eq!(strip.matches("role=\"switch\"").count(), 5);
    assert_eq!(readout("master-tune-hz", 440.), "440.0 Hz");
    assert_eq!(rotary::dial_degrees("master-tune-hz", 0.5), 0.);
    assert_eq!(readout("tempo-bpm", 112.), "112 BPM");
    assert_eq!(readout("bend-vco-depth", 2.), "±2.00 st");
}

#[test]
fn tabs_cover_the_signal_path_and_keep_part_selection_available() {
    let panel = faceplate();
    let shell = include_str!("../../package/web/play.html");
    assert!(shell.contains(">RACKFORGE INSTRUMENTS</text>"));
    assert_eq!(panel.matches("role=\"tab\"").count(), 8);
    assert_eq!(panel.matches("role=\"tabpanel\"").count(), 8);
    assert_eq!(panel.matches("aria-selected=\"true\"").count(), 1);
    assert!(panel.contains(r#"aria-controls="filter" aria-selected="true""#));
    let (navigation, workspace) = panel.split_once(r#"<div class="workspace">"#).unwrap();
    assert!(navigation.contains(r#"class="edit-part""#));
    for (section, _) in layout::MODULES {
        assert_eq!(
            workspace
                .matches(&format!(r#"section aria-label="{section}""#))
                .count(),
            1
        );
    }
    for tab in navigation.split(r#"aria-controls=""#).skip(1) {
        let target = tab.split('"').next().unwrap();
        let id = format!(r#"role="tabpanel" id="{target}" aria-labelledby="tab-{target}""#);
        assert_eq!(workspace.matches(&id).count(), 1);
        assert_eq!(
            workspace.contains(&format!("{id} hidden")),
            target != "filter"
        );
    }
    assert_eq!(panel.matches("class=\"split-step\"").count(), 2);
}
