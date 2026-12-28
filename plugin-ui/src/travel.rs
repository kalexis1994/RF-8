//! Invert the patch-sheet translator for physical slider travel.
use crate::modulation_depth::manual_width;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn physical_position(id: &str, value: f64, minimum: f64, maximum: f64) -> f64 {
    let value = value.clamp(minimum, maximum);
    match id {
        "lfo-rate-hz" => (value / minimum).ln() / (maximum / minimum).ln(),
        "vibrato-depth" => (value / maximum).cbrt(),
        "pulse-width" => manual_position(value),
        _ => (value - minimum) / (maximum - minimum),
    }
}

fn manual_position(width: f64) -> f64 {
    if width >= 0.5 {
        return 0.;
    }
    let mut low = 0;
    let mut high = 255;
    while high - low > 1 {
        let middle = (low + high) / 2;
        if manual_width(f64::from(middle) / 255.) > width {
            low = middle;
        } else {
            high = middle;
        }
    }
    let left = f64::from(low) / 255.;
    let right = f64::from(high) / 255.;
    if manual_width(left) - width < width - manual_width(right) {
        left
    } else {
        right
    }
}

/// Several adjacent DAC codes near a square wave share one host value.
/// Skip those codes for keyboard input so a single key always makes progress.
#[wasm_bindgen]
pub fn manual_key_position(previous: u8, requested: u8, step: f64) -> f64 {
    let quantized = |code: u8| (manual_width(f64::from(code) / 255.) / step).round();
    let mut code = requested;
    let start = quantized(previous);
    while code != 0 && code != 255 && code != previous && quantized(code) == start {
        if code > previous {
            code += 1;
        } else {
            code -= 1;
        }
    }
    f64::from(code) / 255.
}

#[wasm_bindgen]
pub fn panel_value(id: &str, position: f64, minimum: f64, maximum: f64, step: f64) -> f64 {
    let fraction = position.clamp(0., 1.);
    let value = match id {
        "lfo-rate-hz" => minimum * (maximum / minimum).powf(fraction),
        "vibrato-depth" => maximum * fraction.powi(3),
        "pulse-width" => manual_width(fraction),
        _ => minimum + fraction * (maximum - minimum),
    };
    (minimum + ((value - minimum) / step).round() * step).clamp(minimum, maximum)
}
