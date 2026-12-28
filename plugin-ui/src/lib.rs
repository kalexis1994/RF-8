//! RF-8 control surface. This module never runs on the audio thread.
mod faceplate;
mod layout;
use layout::{Hardware, MODULES};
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
    let Some(control) = MODULES
        .iter()
        .flat_map(|(_, controls)| *controls)
        .find(|control| control.id == id)
    else {
        return String::new();
    };
    match control.hardware {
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
    [0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f]
        .get(digit as usize)
        .copied()
        .unwrap_or(0x40)
}

#[cfg(test)]
mod tests;
