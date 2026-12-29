//! The RF-5 lighting convention: a distant source above the upper left.
//! Coordinates are relative to the panel centre, with screen Y pointing down.
//! Z is the distance in front of the panel, in the same units.
use wasm_bindgen::prelude::*;

struct Light {
    x: f64,
    y: f64,
    z: f64,
}

const KEY_LIGHT: Light = Light {
    x: -1.,
    y: -1.,
    z: 1.2,
};

impl Light {
    fn shadow(&self, height: f64) -> (f64, f64) {
        (-height * self.x / self.z, -height * self.y / self.z)
    }

    fn gradient(&self, relief: f64) -> String {
        // Raised profiles keep a steeper top-to-bottom roll-off than flat paint.
        let x = self.x * relief;
        let scale = 0.5 / x.hypot(self.y);
        let (x, y) = (x * scale, self.y * scale);
        format!(
            r#"x1="{:.4}" y1="{:.4}" x2="{:.4}" y2="{:.4}""#,
            0.5 + x,
            0.5 + y,
            0.5 - x,
            0.5 - y
        )
    }

    fn glint(&self) -> (f64, f64) {
        let scale = 0.4 / self.x.hypot(self.y);
        (0.5 + self.x * scale, 0.5 + self.y * scale)
    }
}

#[wasm_bindgen]
pub fn panel_lighting() -> String {
    let (x, y) = KEY_LIGHT.shadow(1.);
    let (cx, cy) = KEY_LIGHT.glint();
    let angle = x.atan2(-y).to_degrees().rem_euclid(360.);
    format!(
        "--cast-x:{x:.4}px;--cast-y:{y:.4}px;--shade:{angle:.2}deg;--glint:{:.2}% {:.2}%;",
        100. * cx,
        100. * cy
    )
}

pub fn hardware() -> String {
    let (cx, cy) = KEY_LIGHT.glint();
    let (x, y) = KEY_LIGHT.shadow(6.);
    [
        include_str!("../art/hardware.svg"),
        include_str!("../art/rotary.svg"),
    ]
    .concat()
    .replace("data-flat-light=\"true\"", &KEY_LIGHT.gradient(1.))
    .replace("data-bevel-light=\"true\"", &KEY_LIGHT.gradient(0.2))
    .replace(
        "data-rim-light=\"true\"",
        &format!(r#"cx="{cx:.4}" cy="{cy:.4}""#),
    )
    .replace("data-cast=\"true\"", &format!(r#"dx="{x:.3}" dy="{y:.3}""#))
}

#[test]
fn highlights_and_casts_follow_the_same_source() {
    for lamp in [
        KEY_LIGHT,
        Light {
            x: 1.,
            y: -2.,
            z: 3.,
        },
    ] {
        let (x, y) = lamp.shadow(1.);
        let (cx, cy) = lamp.glint();
        assert!(x * (cx - 0.5) < 0. && y * (cy - 0.5) < 0.);
        assert_eq!(lamp.shadow(2.), (2. * x, 2. * y));
    }
    let svg = hardware();
    assert!(!svg.contains("data-"));
    assert!(svg.contains(&KEY_LIGHT.gradient(1.)));
    assert!(svg.contains(&KEY_LIGHT.gradient(0.2)));
}
