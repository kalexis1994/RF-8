//! Exercise the same public projection and action resolver as Desktop.
use rackforge_plugin_api::ParameterSchema;
use rackforge_plugin_sdk::Processor;
use rackforge_surface_runtime::{
    ActiveMode, Input, Menu, PlayPlugin, PlaySound,
    small::{Body, PixelFormat, PlaySymbol, PluginInterface, Viewport},
};
use rf8::Rf8Processor;
use serde_json::{Value, json};

const ID: &str = "org.rackforge.rf-8";
const SMALL: &str = include_str!("../package/metadata/small.json");
const SCHEMA: &str = include_str!("../package/metadata/parameters.json");

fn instrument() -> (PluginInterface, Menu) {
    let symbol = PlaySymbol::from_svg(
        Some(include_str!("../package/branding/symbol-small.svg")),
        Some(include_str!("../package/branding/symbol-medium.svg")),
        Some(include_str!("../package/branding/symbol-large.svg")),
    )
    .unwrap();
    let ui = PluginInterface::parse(SMALL, ID, &symbol).unwrap();
    let schema: ParameterSchema = serde_json::from_str(SCHEMA).unwrap();
    schema.validate().unwrap();
    let mut synth = Rf8Processor::default();
    assert!(synth.load_preset("jp-35"));
    let values: Vec<_> = schema
        .parameters
        .iter()
        .map(|p| (p.index, synth.get_parameter(p.index).unwrap()))
        .collect();
    let mut menu = Menu::default();
    menu.set_play_plugins(vec![PlayPlugin::new("one", ID, "RF-8")], Some("one"));
    menu.sync_active_plugin(
        "one",
        ID,
        "RF-8",
        vec![PlaySound::new("jp-35", "35 Lo Brass", "Factory", "")],
        Some("jp-35"),
    );
    menu.sync_plugin_parameters(schema, values);
    menu.sync_active_mode(ActiveMode::Play);
    menu.show_small_active_mode();
    (ui, menu)
}

#[test]
fn sections_render_and_return_from_their_editors() {
    let (ui, mut menu) = instrument();
    let doc: Value = serde_json::from_str(SMALL).unwrap();
    let sections = doc["home"]["sections"].as_array().unwrap();
    for (index, section) in sections.iter().enumerate() {
        for (width, height) in [(128, 64), (240, 128), (480, 272)] {
            let viewport = Viewport::new(width, height).unwrap();
            let mut screen = menu.render_small_with_interface(viewport, |_| Some(&ui));
            screen.stage = Some(
                rackforge_surface_runtime::small::StageHeader::Play {
                    plugin: "RF-8".into(),
                    short_name: "RF-8".into(),
                    sound: Some("35 Lo Brass".into()),
                }
                .sample(viewport, Default::default()),
            );
            assert_eq!(screen.title, section["title"]);
            assert!(matches!(screen.body, Body::PluginHome(_)));
            let frame = screen.artwork();
            for format in [
                PixelFormat::MonoPages,
                PixelFormat::Rgb888,
                PixelFormat::Rgb565Be,
            ] {
                assert_eq!(frame.encode(format).len(), format.frame_bytes(viewport));
            }
            if std::env::var_os("RF8_RENDER_SMALL").is_some() {
                std::fs::write(
                    format!("target/section-{index}-{width}.rgb"),
                    frame.encode(PixelFormat::Rgb888),
                )
                .unwrap();
            }
        }
        menu.apply_small_input(Input::EncoderPress, |_| Some(&ui));
        let editor = menu.render_small_with_interface(Viewport::KEYLAB, |_| Some(&ui));
        assert!(!matches!(editor.body, Body::PluginHome(_)));
        menu.apply_small_input(Input::Button4, |_| Some(&ui));
        assert_eq!(
            menu.render_small_with_interface(Viewport::KEYLAB, |_| Some(&ui))
                .title,
            section["title"]
        );
        menu.apply_small_input(Input::Button3, |_| Some(&ui));
    }
    assert_eq!(
        menu.render_small_with_interface(Viewport::KEYLAB, |_| Some(&ui))
            .title,
        sections[0]["title"]
    );
}

#[test]
fn every_small_action_produces_an_edit_for_its_declared_parameter() {
    let (ui, menu) = instrument();
    let spec: Value = serde_json::from_str(SMALL).unwrap();
    let schema: ParameterSchema = serde_json::from_str(SCHEMA).unwrap();
    let actions = spec["actions"].as_array().unwrap();
    let controls: Vec<_> = (1..=actions.len())
        .map(|n| json!({"input":format!("pad{n}"),"label":format!("Pad {n}")}))
        .collect();
    let layout = serde_json::from_value(json!({"guide":"bank","controls":controls})).unwrap();
    let guide = menu.plugin_actions("one", &ui, &layout).unwrap();
    let mut synth = Rf8Processor::default();
    assert!(synth.load_preset("jp-35"));
    for (i, action) in actions.iter().enumerate() {
        let edit = guide
            .edit(i as u8 + 1)
            .unwrap_or_else(|| panic!("Unbound action {action}"));
        assert_eq!(
            schema.parameters[edit.index as usize].id,
            action["parameter"]
        );
        assert!(synth.set_parameter(edit.index, edit.value));
        assert_eq!(synth.get_parameter(edit.index), Some(edit.value));
    }
}

#[test]
fn program_addresses_and_page_hints_cover_the_entire_catalog() {
    let spec: Value = serde_json::from_str(SMALL).unwrap();
    let schema: ParameterSchema = serde_json::from_str(SCHEMA).unwrap();
    let pages = spec["pages"].as_array().unwrap();
    let mut seen = std::collections::BTreeSet::new();
    for page in pages {
        for hint in page["controls"].as_array().unwrap() {
            let id = hint["parameter"].as_str().unwrap();
            assert!(seen.insert(id));
            assert!(
                schema
                    .parameters
                    .iter()
                    .any(|p| p.id == id && p.page == page["page"])
            );
        }
    }
    assert_eq!(seen.len(), schema.parameters.len());
    let catalog: Value =
        serde_json::from_str(include_str!("../package/metadata/presets.json")).unwrap();
    let cards = spec["programs"]["items"].as_array().unwrap();
    let programs = catalog["presets"].as_array().unwrap();
    assert_eq!(cards.len(), programs.len());
    for (card, preset) in cards.iter().zip(programs) {
        assert_eq!(card["program"], preset["id"]);
        let (bank, number) = preset["id"].as_str().unwrap().split_once('-').unwrap();
        let address = match bank {
            "jp" => number.to_owned(),
            "radio" => format!("A{}", &number[1..]),
            "screen" => format!("B{}", &number[1..]),
            "workshop" => format!("C{}", &number[1..]),
            "modern" => format!("D{}", &number[1..]),
            _ => panic!("Unexpected program bank"),
        };
        assert!(preset["name"].as_str().unwrap().starts_with(&address));
        if bank == "jp" {
            assert_eq!(card["address"], address);
        } else {
            // SMALL only accepts numeric addresses alongside the sheet layout.
            assert!(card.get("address").is_none());
        }
    }
}

#[test]
fn program_cards_and_carousel_shortcuts_are_reachable() {
    let (ui, mut menu) = instrument();
    let render = |menu: &Menu| menu.render_small_with_interface(Viewport::KEYLAB, |_| Some(&ui));
    menu.open_small_programs();
    let program = render(&menu);
    assert!(matches!(program.body, Body::Program(_)));
    menu.open_small_programs();
    menu.apply_small_input(Input::Button1, |_| Some(&ui));
    let mut names = std::collections::BTreeSet::new();
    for _ in 0..16 {
        let screen = render(&menu);
        let Body::Play(entry) = screen.body else {
            panic!("Expected a menu entry")
        };
        names.insert(entry.label);
        menu.apply_small_input(Input::EncoderRight, |_| Some(&ui));
    }
    for expected in ["VCF", "TUNE", "Lower VCO", "Lower VCF", "Lower ENV"] {
        assert!(names.contains(expected), "{expected} not in {names:?}");
    }
}
