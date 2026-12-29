//! One mounted set of controls per part. Selecting a page only changes visibility.
use crate::{faceplate, keyboard};
use std::fmt::Write;

struct Page {
    id: &'static str,
    label: &'static str,
    modules: &'static [&'static str],
    part: bool,
}

const fn part(id: &'static str, label: &'static str, modules: &'static [&'static str]) -> Page {
    Page {
        id,
        label,
        modules,
        part: true,
    }
}

const fn shared(id: &'static str, label: &'static str, modules: &'static [&'static str]) -> Page {
    Page {
        id,
        label,
        modules,
        part: false,
    }
}

const PAGES: &[Page] = &[
    part("modulation", "LFO / MOD", &["LFO", "VCO MODULATOR"]),
    part("oscillators", "VCO", &["VCO-1", "VCO-2"]),
    part("filter", "VCF / VCA", &["MIX", "HPF", "VCF", "VCA"]),
    part("contours", "ENV", &["ENV-1", "ENV-2"]),
    shared("arpeggio", "ARP / TUNE", &["MASTER", "ARPEGGIO"]),
    shared("performance", "BENDER", &["BENDER", "LFO MOD"]),
    shared("keyboard", "KEYS", &["PORTAMENTO"]),
    shared("extended", "MORE", &[]),
];

pub fn render(html: &mut String) {
    html.push_str(
        r#"<div class="navigation keybank"><div role="tablist" aria-label="Panel sections">"#,
    );
    for Page { id, label, .. } in PAGES {
        let selected = *id == "filter";
        let order = if selected { 0 } else { -1 };
        write!(html,r#"<button role="tab" id="tab-{id}" aria-controls="{id}" aria-selected="{selected}" tabindex="{order}">{label}</button>"#).unwrap();
    }
    html.push_str("</div>");
    html.push_str(include_str!("../art/part_selector.html"));
    html.push_str(r#"</div><div class="workspace">"#);
    for Page {
        id, modules, part, ..
    } in PAGES
    {
        let hidden = if *id == "filter" { "" } else { " hidden" };
        write!(
            html,
            r#"<div role="tabpanel" id="{id}" aria-labelledby="tab-{id}"{hidden}>"#
        )
        .unwrap();
        if !modules.is_empty() {
            let kind = if *part { "voice-patch" } else { "performance" };
            write!(html, r#"<div class="strip {kind}">"#).unwrap();
            for module in *modules {
                faceplate::section(html, module, *part);
            }
            match *id {
                "performance" => html.push_str(include_str!("../art/lever.html")),
                "keyboard" => html.push_str(&keyboard::render()),
                _ => (),
            }
            html.push_str("</div>");
        }
        html.push_str("</div>");
    }
    html.push_str("</div>");
}
