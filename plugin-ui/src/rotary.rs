//! Shared scale geometry for both the printed detents and the moving index.
use crate::layout::{Hardware, lookup};
use std::fmt::Write;
use wasm_bindgen::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum DialKind {
    WaveLfo,
    WaveOne,
    WaveTwo,
    Octave,
    Coarse,
    Fine,
    Mix,
    Volume,
    Tuning,
    Rise,
    Balance,
    GlideTime,
}
use DialKind::*;

impl DialKind {
    fn stops(self) -> &'static [&'static str] {
        match self {
            WaveLfo => &["sine", "saw", "square", "RANDOM"],
            WaveOne => &["triangle", "saw", "pulse", "square"],
            WaveTwo => &["sine", "saw", "pulse", "NOISE"],
            Octave => &["16′", "8′", "4′", "2′"],
            _ => &[],
        }
    }

    pub fn readout(self, value: f64) -> String {
        match self {
            Balance if (value - 0.5).abs() < 0.0001 => "Center".into(),
            Balance => format!(
                "{} {:.0}%",
                if value < 0.5 { "Lower" } else { "Upper" },
                (value - 0.5).abs() * 200.
            ),
            Volume | GlideTime => format!("{:.1}", value * 10.),
            Tuning => format!("{value:.1} Hz"),
            Rise => format!("{value:.2} s"),
            Fine => format!("{value:+.0} ct"),
            Coarse => format!("{value:+.0} st"),
            Mix => format!("{:.0} / {:.0}", 100. - value * 100., value * 100.),
            _ => {
                let index = (value.round() as i32 + i32::from(self == Octave)).clamp(0, 3);
                match self.stops()[index as usize] {
                    "saw" if self == WaveLfo => "Ramp".into(),
                    "RANDOM" => "Random (S&H)".into(),
                    text => text.to_uppercase(),
                }
            }
        }
    }

    fn sweep(self) -> f64 {
        match self {
            Fine | Coarse | Mix | Volume | Tuning | Rise | Balance | GlideTime => 135.,
            _ => 60.,
        }
    }

    pub fn markup(self) -> String {
        let mut scale = String::new();
        if !self.stops().is_empty() {
            for (index, label) in self.stops().iter().enumerate() {
                let angle = self.sweep() * (index as f64 * 2. / 3. - 1.);
                tick(&mut scale, angle, 49);
                let x = 40. + 61. * angle.to_radians().sin();
                let y = 165. - 61. * angle.to_radians().cos();
                if label.starts_with(|c: char| c.is_ascii_lowercase()) {
                    write!(scale, r##"<use href="#{label}" x="{x:.2}" y="{y:.2}"/>"##).unwrap();
                } else {
                    write!(
                        scale,
                        r#"<text class="detent" x="{x:.2}" y="{:.2}">{label}</text>"#,
                        y + 5.
                    )
                    .unwrap();
                }
            }
        } else {
            let intervals = if self == Coarse { 16 } else { 10 };
            for index in 0..=intervals {
                let angle = self.sweep() * (2. * f64::from(index) / f64::from(intervals) - 1.);
                let major = if self == Coarse {
                    index % 4 == 0
                } else {
                    index % 5 == 0
                };
                tick(&mut scale, angle, if major { 54 } else { 49 });
            }
            scale.push_str(match self {
                Coarse=>r##"<path class="ink" d="M-74 82V61h31m56 0h27v21M0 205A57 57 0 1 1 80 205"/>
                  <text x="-17" y="66">RANGE</text>
                  <text x="40" y="100">8′</text><text x="-25" y="143">16′</text><text x="105" y="143">4′</text>
                  <text x="-8" y="218">32′</text><text x="88" y="218">2′</text>"##,
                Balance => r#"<text x="40" y="102">0</text><text class="number" x="5" y="225">LOWER</text><text class="number" x="76" y="225">UPPER</text>"#,
                Volume | Rise | GlideTime => r#"<text x="40" y="102">5</text><text x="-3" y="218">0</text><text x="83" y="218">10</text>"#,
                Tuning | Fine=>r#"<text x="40" y="102">0</text><text x="-3" y="218">−</text><text x="83" y="218">+</text>"#,
                Mix=>r##"<text x="40" y="100">5</text>
                  <path class="ink" d="M10 275V223m-4 8 4-8 4 8M70 275V223m-4 8 4-8 4 8"/>
                  <rect x="-18" y="281" width="56" height="17" class="tag"/><text class="source" x="10" y="294">VCO-1</text>
                  <rect x="42" y="281" width="56" height="17" class="tag"/><text class="source" x="70" y="294">VCO-2</text>"##,
                _=>unreachable!(),
            });
        }
        scale.push_str(r##"<use href="#dial" x="40" y="165"/><g transform="translate(40 160)"><use href="#pointer" class="moving"/></g>"##);
        scale
    }
}

fn tick(scale: &mut String, angle: f64, length: i32) {
    write!(scale,r#"<path class="ink" transform="translate(40 165) rotate({angle:.2})" d="M0 -41V-{length}"/>"#).unwrap();
}

#[wasm_bindgen]
pub fn dial_degrees(id: &str, fraction: f64) -> f64 {
    if let Some(Hardware::Dial(dial)) = lookup(id).map(|control| control.hardware) {
        dial.sweep() * (fraction.clamp(0., 1.) * 2. - 1.)
    } else {
        0.
    }
}
