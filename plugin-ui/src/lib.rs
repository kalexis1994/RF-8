//! RF-8 control surface. This module never runs on the audio thread.
mod faceplate;
mod keyboard;
mod layout;
mod lighting;
mod pages;
mod rotary;
mod routing;
mod travel;
// Use the same PWM transfer function as the factory patch compiler.
#[path = "../../build_support/emitter.rs"]
mod emitter;
#[allow(dead_code)]
#[path = "../../build_support/modulation_depth.rs"]
mod modulation_depth;
#[path = "../../src/pulse_width.rs"]
mod pulse_width;

use layout::{Hardware, lookup};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn faceplate() -> String {
    faceplate::render()
}

/// Convert normalized travel into the vertical position of the cap in SVG units.
#[wasm_bindgen]
pub fn actuator_y(fraction: f64, stepped: bool) -> f64 {
    let travel = if stepped { 114. } else { 150. };
    165. + (0.5 - fraction.clamp(0., 1.)) * travel
}

#[wasm_bindgen]
pub fn travel_fraction(y: f64, stepped: bool) -> f64 {
    let travel = if stepped { 114. } else { 150. };
    (0.5 + (165. - y) / travel).clamp(0., 1.)
}

#[wasm_bindgen]
pub fn readout(id: &str, value: f64) -> String {
    if id == "stereo-echo" {
        return if value == 0. {
            "Off".into()
        } else {
            format!("{:.0}%", value * 100.)
        };
    }
    if id == "stereo-width" {
        return if value == 0. {
            "Original".into()
        } else {
            format!("{:.0}%", value * 100.)
        };
    }
    let Some(control) = lookup(id) else {
        return String::new();
    };
    match control.hardware {
        Hardware::Dial(kind) => kind.readout(value),
        Hardware::ThreeWay(choice) => choice
            .positions()
            .into_iter()
            .find(|(_, code)| *code == value as u8)
            .map_or("", |(label, _)| label)
            .into(),
        Hardware::Fader if id == "tempo-bpm" => format!("{value:.0} BPM"),
        Hardware::Fader if id == "bend-vco-depth" => format!("±{value:.2} st"),
        Hardware::Fader if id == "lfo-rate-hz" => format!("{value:.2} Hz"),
        Hardware::Fader if id == "lfo-delay-seconds" => format!("{value:.2} s"),
        Hardware::Fader if id == "vibrato-depth" => format!("{value:.3} st"),
        Hardware::Fader if id == "pulse-width" => format!("{:.1}%", value * 100.),
        Hardware::HighPass => format!("{:.1}", value * 10.),
        Hardware::Toggle(up, down) => if value < 0.5 { up } else { down }.to_owned(),
        Hardware::Polarity => if value < 0.5 { "Normal" } else { "Inverted" }.to_owned(),
        Hardware::Steps => {
            if value == 0. {
                "Off".into()
            } else {
                format!("{value:.0}")
            }
        }
        Hardware::Bipolar => format!("{:+.1}", value * 10.),
        Hardware::Fader if id == "keyboard-tracking" => format!("{:.0}%", value * 100.),
        Hardware::Fader => format!("{:.1}", value * 10.),
    }
}

// Seven segments in clockwise order starting at the top, followed by the center bar.
#[wasm_bindgen]
pub fn display_segments(digit: u8) -> u8 {
    // Decimal digits, dash, then the bank letters A, b, C and d.
    [
        0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f, 0x40, 0x77, 0x7c, 0x39, 0x5e,
    ]
    .get(digit as usize)
    .copied()
    .unwrap_or(0x40)
}

#[cfg(test)]
mod tests;
