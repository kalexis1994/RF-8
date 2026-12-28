//! Physical order follows the right-hand panel of the JP-8.
use crate::rotary::{DialKind, DialKind::*};
use crate::routing::Choice;
use Hardware::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Hardware {
    Fader,
    Bipolar,
    Toggle(&'static str, &'static str),
    Polarity,
    Steps,
    Dial(DialKind),
    HighPass,
    ThreeWay(Choice),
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
const ON_OFF: Hardware = Toggle("OFF", "ON");

impl Control {
    pub fn width(&self) -> u16 {
        match self.hardware {
            Dial(WaveLfo | WaveTwo) => 168,
            Dial(WaveOne) => 152,
            Dial(Octave | Mix) => 128,
            Dial(Coarse) => 148,
            Dial(Fine) => 112,
            Dial(Volume | Tuning | Rise | Balance | GlideTime) => 120,
            ThreeWay(Choice::Portamento) => 138,
            ThreeWay(_) => 108,
            HighPass => 104,
            _ => 80,
        }
    }
}

pub fn lookup(id: &str) -> Option<&'static Control> {
    MODULES
        .iter()
        .flat_map(|(_, controls)| *controls)
        .find(|control| control.id == id)
}

pub const MODULES: &[(&str, &[Control])] = &[
    (
        "LFO",
        &[
            control("lfo-rate-hz", "RATE", Fader, ""),
            control("lfo-delay-seconds", "DELAY|TIME", Fader, ""),
            control("lfo-shape", "WAVE FORM", Dial(WaveLfo), ""),
        ],
    ),
    (
        "VCO MODULATOR",
        &[
            control("vibrato-depth", "LFO|MOD", Fader, "LFO"),
            control("pitch-envelope-depth", "ENV|MOD", Bipolar, "ENV-1"),
            control("pitch-modulation-target", "", ThreeWay(Choice::Pitch), ""),
            control("pulse-width", "", Fader, ""),
            control("pulse-width-modulation", "", Fader, ""),
            control("pwm-source", "", ThreeWay(Choice::Pwm), ""),
        ],
    ),
    (
        "VCO-1",
        &[
            control("cross-modulation", "CROSS|MOD", Fader, "VCO-2"),
            control("oscillator-one-octave", "RANGE", Dial(Octave), ""),
            control("oscillator-one-waveform", "WAVEFORM", Dial(WaveOne), ""),
        ],
    ),
    (
        "VCO-2",
        &[
            control("oscillator-sync", "SYNC", Toggle("OFF", "ON"), "VCO-1"),
            control(
                "oscillator-two-low-range",
                "",
                Toggle("NORMAL", "LOW FREQ"),
                "",
            ),
            control("oscillator-two-semitones", "", Dial(Coarse), ""),
            control("oscillator-two-cents", "FINE|TUNE", Dial(Fine), ""),
            control("oscillator-two-waveform", "WAVEFORM", Dial(WaveTwo), ""),
        ],
    ),
    (
        "MIX",
        &[control("oscillator-mix", "SOURCE|MIX", Dial(Mix), "")],
    ),
    (
        "HPF",
        &[control("highpass-cutoff", "CUT OFF|FREQ", HighPass, "")],
    ),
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
            control("envelope-one-key-follow", "KEY|FOLLOW", ON_OFF, "KYBD"),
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
            control("envelope-two-key-follow", "KEY|FOLLOW", ON_OFF, "KYBD"),
        ],
    ),
    (
        "MASTER",
        &[
            control("output-level", "VOLUME", Dial(Volume), ""),
            control("part-balance", "BALANCE", Dial(Balance), ""),
            control("master-tune-hz", "MASTER|TUNE", Dial(Tuning), ""),
        ],
    ),
    ("ARPEGGIO", &[control("tempo-bpm", "RATE", Fader, "LOCAL")]),
    (
        "BENDER",
        &[
            control("bend-vco-one", "VCO-1", ON_OFF, ""),
            control("bend-vco-two", "VCO-2", ON_OFF, ""),
            control("bend-vcf", "VCF", ON_OFF, ""),
            control("bend-vco-depth", "VCO", Fader, "BEND"),
            control("bend-vcf-depth", "VCF", Fader, "BEND"),
        ],
    ),
    (
        "LFO MOD",
        &[
            control("pad-vco-enabled", "VCO", ON_OFF, ""),
            control("pad-vcf-enabled", "VCF", ON_OFF, ""),
            control("pad-vco-depth", "VCO", Fader, "MOD"),
            control("pad-vcf-depth", "VCF", Fader, "MOD"),
            control("pad-rise-seconds", "RISE|TIME", Dial(Rise), ""),
        ],
    ),
    (
        "PORTAMENTO",
        &[
            control("portamento-time", "TIME", Dial(GlideTime), ""),
            control("portamento-mode", "", ThreeWay(Choice::Portamento), ""),
        ],
    ),
];
