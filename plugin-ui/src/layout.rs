//! Physical order follows the right-hand panel of the JP-8.
use Hardware::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Hardware {
    Fader,
    Bipolar,
    Toggle(&'static str, &'static str),
    Polarity,
    Steps,
}
pub struct Control {
    pub id: &'static str,
    pub legend: &'static str,
    pub hardware: Hardware,
    pub source: &'static str,
}

const fn control(
    id: &'static str,
    legend: &'static str,
    hardware: Hardware,
    source: &'static str,
) -> Control {
    Control {
        id,
        legend,
        hardware,
        source,
    }
}
const KEY_FOLLOW: Hardware = Toggle("OFF", "ON");

pub const MODULES: &[(&str, &[Control])] = &[
    (
        "VCF",
        &[
            control("filter-cutoff", "CUT OFF|FREQ", Fader, ""),
            control("resonance", "RES", Fader, ""),
            control(
                "filter-slope",
                "SLOPE",
                Toggle("−12dB/OCT", "−24dB/OCT"),
                "",
            ),
            control("filter-envelope-depth", "ENV|MOD", Bipolar, ""),
            control("filter-envelope-source", "", Toggle("ENV-1", "ENV-2"), ""),
            control("filter-lfo-depth", "LFO|MOD", Fader, "LFO"),
            control("keyboard-tracking", "KEY|FOLLOW", Fader, "KYBD"),
        ],
    ),
    (
        "VCA",
        &[
            control("vca-level", "LEVEL", Fader, "ENV-2"),
            control("vca-lfo-modulation", "LFO|MOD", Steps, "LFO"),
        ],
    ),
    (
        "ENV-1",
        &[
            control("envelope-one-attack", "A", Fader, ""),
            control("envelope-one-decay", "D", Fader, ""),
            control("envelope-one-sustain", "S", Fader, ""),
            control("envelope-one-release", "R", Fader, ""),
            control("envelope-one-key-follow", "KEY|FOLLOW", KEY_FOLLOW, "KYBD"),
            control("envelope-one-polarity", "POLARITY", Polarity, ""),
        ],
    ),
    (
        "ENV-2",
        &[
            control("envelope-two-attack", "A", Fader, ""),
            control("envelope-two-decay", "D", Fader, ""),
            control("envelope-two-sustain", "S", Fader, ""),
            control("envelope-two-release", "R", Fader, ""),
            control("envelope-two-key-follow", "KEY|FOLLOW", KEY_FOLLOW, "KYBD"),
        ],
    ),
];
