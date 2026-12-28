use super::layout::{Control, Hardware::*, MODULES};
use std::fmt::Write;

pub fn render() -> String {
    let mut html = include_str!("../art/hardware.svg").to_owned();
    for (module, controls) in MODULES {
        write!(html,r#"<section aria-label="{module}" style="--lanes:{}"><h2><span>{module}</span></h2><div class="lanes">"#,controls.len()).unwrap();
        for control in *controls {
            lane(&mut html, control);
        }
        html.push_str("</div></section>");
    }
    html
}

fn lane(html: &mut String, control: &Control) {
    let id = control.id;
    let toggle = matches!(control.hardware, Toggle(..) | Polarity);
    let kind = match control.hardware {
        Steps => "steps",
        Toggle(..) | Polarity => "lever",
        _ => "slider",
    };
    write!(html,r#"<div class="lane {kind}" data-control="{id}"><svg viewBox="0 0 80 304" aria-hidden="true">"#).unwrap();
    if !control.legend.is_empty() {
        html.push_str(r##"<use href="#arrow" x="40" y="3"/>"##);
        for (line, text) in control.legend.rsplit('|').enumerate() {
            write!(html, r#"<text x="40" y="{}">{text}</text>"#, 65 - line * 15).unwrap();
        }
    }
    if !control.source.is_empty() {
        html.push_str(r##"<use href="#arrow" x="40" y="255"/>"##);
        tag(html, 294, control.source);
    }
    match control.hardware {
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
