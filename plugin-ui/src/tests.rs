use super::*;
use serde_json::Value;
use std::collections::HashSet;

#[test]
fn all_twenty_targets_match_the_schema_once() {
    let schema: Value =
        serde_json::from_str(include_str!("../../package/metadata/parameters.json")).unwrap();
    let html = faceplate();
    let ids: HashSet<_> = schema["parameters"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| {
            matches!(p["page"].as_str(), Some("filter" | "env1" | "env2"))
                && !matches!(
                    p["id"].as_str(),
                    Some("highpass-cutoff" | "vcf-calibration" | "vcf-spread")
                )
        })
        .map(|p| p["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids.len(), 20);
    for id in ids {
        assert_eq!(html.matches(&format!("data-control=\"{id}\"")).count(), 1);
    }
    assert_eq!(html.matches("data-control=").count(), 20);
    assert_eq!(html.matches("role=\"switch\"").count(), 5);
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
    assert_eq!(readout("filter-slope", 1.), "−24dB/OCT");
    assert_eq!(readout("envelope-one-polarity", 0.), "Normal");
    assert_eq!(display_segments(8), 127);
    assert_eq!(display_segments(10), 64);
}
