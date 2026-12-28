//! Translate the printed panel positions into RF-8 parameter units at build time.
use serde_json::{Value, json};
use std::collections::BTreeMap;

type Panel<'a> = BTreeMap<&'a str, &'a str>;

fn controls(panel: &Panel<'_>) -> Value {
    let number = |key: &str| panel[key].parse::<i32>().unwrap();
    let fraction = |key: &str| {
        let value = number(key);
        assert!((0..=100).contains(&value), "Invalid position for {key}");
        f64::from(value) / 100.
    };
    let switch = |key: &str, labels: &[&str]| {
        labels
            .iter()
            .position(|&label| label == panel[key])
            .unwrap_or_else(|| panic!("Invalid {key}"))
    };
    let manual = panel["pwm_source"] == "manual";
    let width = fraction("pwm_amount");
    let mut values = json!({
        "control-path": 1,
        "lfo-rate-hz": 0.05 * 800_f64.powf(fraction("lfo_rate")),
        "lfo-delay-seconds": 4. * fraction("lfo_delay"),
        "lfo-shape": switch("lfo_shape", &["sine","ramp","square","random"]),
        "vibrato-depth": 12. * fraction("vco_lfo").powi(3),
        "pitch-envelope-depth": fraction("vco_env"),
        "pitch-modulation-target": switch("pitch_target", &["both","one","two"]),
        "pulse-width": if manual { crate::modulation_depth::manual_width(width) } else { 0.5 },
        "pulse-width-modulation": if manual { 0. } else { width },
        "pwm-source": switch("pwm_source", &["lfo","manual","env"]),
        "cross-modulation": fraction("cross_mod"),
        "oscillator-one-octave": switch("range_one_feet", &["16","8","4","2"]) as i32 - 1,
        "oscillator-one-waveform": switch("wave_one", &["triangle","saw","pulse","square"]),
        "oscillator-sync": number("sync"),
        "oscillator-two-low-range": number("low"),
        "oscillator-two-semitones": number("range_two_semitones"),
        "oscillator-two-cents": number("fine_cents"),
        "oscillator-two-waveform": switch("wave_two", &["sine","saw","pulse","noise"]),
        "oscillator-mix": fraction("mix"),
        "highpass-cutoff": fraction("hpf"),
        "filter-cutoff": fraction("cutoff"),
        "resonance": fraction("resonance"),
        "filter-slope": switch("slope", &["12","24"]),
        "filter-envelope-depth": fraction("vcf_env"),
        "filter-envelope-source": switch("env_source", &["1","2"]),
        "filter-lfo-depth": fraction("vcf_lfo"),
        "keyboard-tracking": 1.2 * fraction("tracking"),
        "vca-level": fraction("level"),
        "vca-lfo-modulation": number("tremolo"),
        "envelope-one-polarity": number("inverted"),
    });
    for envelope in ["one", "two"] {
        for stage in ["attack", "decay", "sustain", "release"] {
            values[format!("envelope-{envelope}-{stage}")] =
                json!(fraction(&format!("{stage}_{envelope}")));
        }
        values[format!("envelope-{envelope}-key-follow")] =
            json!(number(&format!("follow_{envelope}")));
    }
    values
}

pub fn programs(catalog: &[Value]) -> Value {
    println!("cargo:rerun-if-changed=programs/factory.csv");
    let mut rows = include_str!("../programs/factory.csv").lines();
    let headers: Vec<_> = rows.next().unwrap().split(',').collect();
    assert_eq!(headers.len(), 39);
    assert_eq!(catalog.len(), 64);
    let mut programs = json!({});
    for (index, preset) in catalog.iter().enumerate() {
        let number = format!("{}{}", index / 8 + 1, index % 8 + 1);
        let id = format!("jp-{number}");
        assert_eq!(preset["id"], id);
        assert_eq!(preset["order"], index);
        let mut fields = rows.next().expect("Missing patch sheet").split(',');
        let panel: Panel = headers.iter().copied().zip(&mut fields).collect();
        assert_eq!(panel.len(), headers.len());
        assert!(fields.next().is_none());
        assert_eq!(panel["number"], number);
        programs[id] = controls(&panel);
    }
    assert!(rows.next().is_none());
    programs
}
