use super::layout::{Control, Hardware::*, MODULES};
use std::fmt::Write;

pub fn render() -> String {
    let mut html = include_str!("../art/hardware.svg").to_owned();
    html.push_str(include_str!("../art/rotary.svg"));
    html.push_str(r#"<div class="strip generators">"#);
    for (module, controls) in MODULES {
        if *module == "MIX" {
            html.push_str(r#"</div><div class="strip processing">"#);
        }
        if *module == "MASTER" {
            html.push_str(r#"</div><div class="strip performance">"#);
        }
        let extra = match *module {
            "ARPEGGIO" => 560,
            "MASTER" => 92,
            _ => 0,
        };
        let units = extra
            + controls
                .iter()
                .filter(|control| control.id != "pulse-width")
                .map(Control::width)
                .sum::<u16>();
        let heading = match *module {
            "MIX" => r#"<span>VCO-1</span><span>VCO-2</span>"#.to_owned(),
            _ => format!("<span>{module}</span>"),
        };
        write!(html,r#"<section aria-label="{module}" style="--units:{units}"><h2>{heading}</h2><div class="lanes">"#).unwrap();
        for control in *controls {
            lane(
                &mut html,
                control,
                !matches!(
                    *module,
                    "MASTER" | "ARPEGGIO" | "BENDER" | "LFO MOD" | "PORTAMENTO"
                ),
            );
        }
        if *module == "MASTER" {
            html.push_str(
                r#"<div class="computune keybank">
                <span id="tune-legend">TUNE</span>
                <button data-control="computune" aria-labelledby="tune-legend" disabled></button>
                <span data-control="tuning-progress"></span>
            </div>"#,
            );
        }
        if *module == "ARPEGGIO" {
            html.push_str(include_str!("../art/arpeggio.html"));
        }
        html.push_str("</div></section>");
    }
    html.push_str(include_str!("../art/lever.html"));
    html.push_str("</div>");
    html.push_str(&crate::keyboard::render());
    html
}

fn lane(html: &mut String, control: &Control, signal_path: bool) {
    let id = control.id;
    let toggle = matches!(control.hardware, Toggle(..) | Polarity);
    let kind = match control.hardware {
        Steps => "steps",
        Dial(_) => "dial",
        ThreeWay(_) => "route",
        Toggle(..) | Polarity => "lever",
        _ => "slider",
    };
    let width = control.width();
    let left = 40 - i32::from(width / 2);
    let extra = match control.hardware {
        ThreeWay(choice) => {
            let [(.., top), (.., middle), (.., bottom)] = choice.positions();
            format!(r#" data-positions="{bottom}{middle}{top}""#)
        }
        _ if id == "pulse-width" => " hidden".to_owned(),
        _ => String::new(),
    };
    write!(html,r#"<div class="lane {kind}" style="--width:{width}" data-control="{id}"{extra}><svg viewBox="{left} 0 {width} 304" aria-hidden="true">"#).unwrap();
    if !control.legend.is_empty() {
        if signal_path && !matches!(id, "vibrato-depth" | "pitch-envelope-depth") {
            html.push_str(r##"<use href="#arrow" x="40" y="3"/>"##);
        }
        for (line, text) in control.legend.rsplit('|').enumerate() {
            write!(html, r#"<text x="40" y="{}">{text}</text>"#, 65 - line * 15).unwrap();
        }
    }
    if !control.source.is_empty() {
        html.push_str(r##"<use href="#arrow" x="40" y="255"/>"##);
        tag(html, 294, control.source);
    }
    match control.hardware {
        Dial(kind) => html.push_str(&kind.markup()),
        ThreeWay(choice) => html.push_str(&choice.markup()),
        HighPass => {
            html.push_str(r##"<path class="ink" d="M8 90h53M8 115h53M8 140h53M8 165h53M8 190h53M8 215h53M8 240h53"/>
                <text class="number" x="77" y="94">HIGH</text><text class="number" x="77" y="244">LOW</text>
                <use href="#slot"/><g class="moving"><use href="#cap" x="40"/></g>"##);
        }
        Fader | Bipolar => {
            let bipolar = control.hardware == Bipolar;
            html.push_str(r##"<use href="#graduations"/>"##);
            let marks = if bipolar {
                ["10", "0", "−10"]
            } else {
                ["10", "5", "0"]
            };
            for (i, mark) in marks.iter().enumerate() {
                write!(
                    html,
                    r#"<text class="number" x="9" y="{}">{mark}</text>"#,
                    94 + i * 75
                )
                .unwrap();
            }
            html.push_str(
                r##"<use href="#slot"/><g class="moving"><use href="#cap" x="40"/></g>"##,
            );
        }
        Steps => {
            for step in 0..=3 {
                write!(
                    html,
                    r#"<text x="60" y="{}">{step}</text>"#,
                    227 - 38 * step
                )
                .unwrap();
            }
            html.push_str(
                r##"<use href="#step-slot"/><g class="moving"><use href="#ribbed" x="36"/></g>"##,
            );
        }
        Toggle(..) | Polarity => {
            if let Toggle(up, down) = control.hardware {
                if id == "filter-envelope-source" {
                    tag(html, 86, up);
                    tag(html, 244, down);
                    html.push_str(r#"<path class="ink" d="M40 100v25m0 78v25M40 256v14h-80v-14m-4 7 4-7 4 7"/>"#);
                } else {
                    write!(
                        html,
                        r#"<text x="40" y="115">{up}</text><text x="40" y="225">{down}</text>"#
                    )
                    .unwrap();
                }
            } else {
                html.push_str(
                    r#"<path class="ink" d="M19 118l6-19 10 9h16l9 10M19 210l6 19 10-9h16l9-10"/>"#,
                );
            }
            html.push_str(r##"<use href="#socket" x="40" y="165"/><use class="stem" href="#toggle" x="40" y="165"/>"##);
        }
    }
    html.push_str("</svg>");
    if toggle {
        html.push_str(r#"<button type="button" role="switch"></button>"#);
    } else {
        html.push_str(r#"<input type="range" aria-orientation="vertical">"#);
    }
    html.push_str("<output></output></div>");
}
fn tag(html: &mut String, y: i32, label: &str) {
    write!(html,r#"<g transform="translate(40 {y})"><rect x="-25" y="-13" width="50" height="17" rx="1" class="tag"/><text class="source">{label}</text></g>"#).unwrap();
}
