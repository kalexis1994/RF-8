//! Validate host metadata and compile named parameter indices and programs.
//! No JSON parsing or string lookup is needed in the audio callback.
#[path = "build_support/amplifier_bias.rs"]
mod amplifier_bias;
#[path = "build_support/emitter.rs"]
mod emitter;
#[path = "build_support/factory.rs"]
mod factory;
#[path = "build_support/filter_bias.rs"]
mod filter_bias;
#[path = "build_support/lfo_tables.rs"]
mod lfo_tables;
#[path = "build_support/mixer_control.rs"]
mod mixer_control;
#[path = "build_support/modulation_depth.rs"]
mod modulation_depth;
#[path = "build_support/noise_diodes.rs"]
mod noise_diodes;
#[path = "build_support/oscillator_tables.rs"]
mod oscillator_tables;
#[path = "src/pulse_width.rs"]
mod pulse_width;
#[path = "build_support/sound_sets.rs"]
mod sound_sets;
#[path = "build_support/switching_diode.rs"]
mod switching_diode;
use serde_json::Value;
use std::{env, fmt::Write, fs, path::PathBuf};

fn read_json(path: &str) -> Value {
    println!("cargo:rerun-if-changed={path}");
    serde_json::from_slice(&fs::read(path).expect(path)).expect(path)
}

// The DSP uses the same numeric lanes for continuous and discrete controls.
// Reject an enum with holes instead of admitting a value the host cannot display.
fn numeric_domain(kind: &Value) -> Value {
    match kind["type"].as_str().unwrap() {
        "trigger" | "meter" => serde_json::json!({"minimum":0, "maximum":0, "default":0, "step":1}),
        "enum" => {
            let choices = kind["choices"].as_array().unwrap();
            for (index, choice) in choices.iter().enumerate() {
                assert_eq!(choice["value"], index);
            }
            serde_json::json!({"minimum":0, "maximum":choices.len()-1, "default":kind["default"], "step":1})
        }
        "boolean" => {
            serde_json::json!({"minimum":0, "maximum":1, "default":u8::from(kind["default"].as_bool().unwrap()), "step":1})
        }
        "float" | "integer" => kind.clone(),
        _ => panic!("Unexpected stored parameter type"),
    }
}

fn main() {
    let schema = read_json("package/metadata/parameters.json");
    let catalog = read_json("package/metadata/presets.json");
    let parameters = schema["parameters"].as_array().unwrap();
    // Reserve host slots 127 and 128 as zero words. Patch offsets stay aligned
    // with parameter indices even as new controls follow the panel telemetry.
    let panel = &parameters[127..129];
    assert_eq!(panel[0]["id"], "computune");
    assert_eq!(panel[1]["id"], "tuning-progress");
    assert_eq!(panel[1]["flags"]["read_only"], true);
    let domains: Vec<_> = parameters
        .iter()
        .map(|p| numeric_domain(&p["kind"]))
        .collect();
    let programs = catalog["presets"].as_array().unwrap();
    let overrides = sound_sets::programs(programs);
    let mut source = format!("pub const PARAMETER_COUNT: usize = {};\n", parameters.len());
    let mut ids = Vec::new();
    for (index, parameter) in parameters.iter().enumerate() {
        assert_eq!(parameter["index"], index, "Preserve parameter order");
        let id = parameter["id"].as_str().unwrap();
        let symbol = id.to_ascii_uppercase().replace('-', "_");
        writeln!(source, "pub const {symbol}: usize = {index};").unwrap();
        ids.push(id);
    }
    source.push_str("pub const PART_BINDINGS: &[(usize,usize)] = &[\n");
    for parameter in parameters.iter().filter(|p| p["page"] == "lower") {
        let lower = parameter["id"].as_str().unwrap();
        let upper = lower.strip_prefix("lower-").unwrap();
        let index = ids.iter().position(|id| *id == upper).unwrap();
        assert_eq!(parameter["kind"], parameters[index]["kind"]);
        let symbol = upper.to_ascii_uppercase().replace('-', "_");
        writeln!(source, "({symbol}, LOWER_{symbol}),").unwrap();
    }
    source.push_str("];\n");
    for property in ["minimum", "maximum", "step", "default"] {
        let values: Vec<_> = domains
            .iter()
            .map(|kind| kind[property].as_f64().unwrap() as f32)
            .collect();
        writeln!(
            source,
            "pub const {}: Parameters = {values:?};",
            if property == "default" {
                "PANEL_DEFAULTS".to_owned()
            } else {
                property.to_ascii_uppercase()
            }
        )
        .unwrap();
    }
    assert_eq!(programs.len(), overrides.as_object().unwrap().len());
    source.push_str("pub const FACTORY_PROGRAMS: &[(&str, Parameters)] = &[\n");
    for (address, program) in programs.iter().enumerate() {
        if address == 64 {
            source.push_str("];\npub const SOUND_SET_PROGRAMS: &[(&str, Parameters)] = &[\n");
        }
        let id = program["id"].as_str().unwrap();
        let edits = overrides[id].as_object().expect("Missing program");
        for key in edits.keys() {
            assert!(
                ids.contains(&key.as_str()) && !key.starts_with("lower-") && key != "upper-program",
                "Unknown parameter {key} in {id}"
            );
        }
        let mut values = Vec::new();
        for ((parameter, key), kind) in parameters.iter().zip(&ids).zip(&domains) {
            let source_id = if parameter["page"] == "lower" {
                key.strip_prefix("lower-").unwrap()
            } else {
                key
            };
            let value = if matches!(*key, "upper-program" | "lower-program") {
                assert_eq!(kind["maximum"], programs.len() - 1);
                address as f64
            } else {
                edits
                    .get(source_id)
                    .unwrap_or(&kind["default"])
                    .as_f64()
                    .unwrap()
            };
            let range = kind["minimum"].as_f64().unwrap()..=kind["maximum"].as_f64().unwrap();
            assert!(range.contains(&value), "{id} / {key} out of range");
            if kind["step"].as_f64() == Some(1.) {
                assert_eq!(value.fract(), 0., "Expected integer {key}");
            }
            values.push(value as f32);
        }
        writeln!(source, "({id:?}, {values:?}),").unwrap();
    }
    source.push_str("];\n");
    println!("cargo:rerun-if-changed=build_support/oscillator_tables.rs");
    println!("cargo:rerun-if-changed=build_support/sine_shaper.rs");
    let mut tables = String::new();
    oscillator_tables::write_tables(&mut tables);
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("oscillator_tables.rs"),
        tables,
    )
    .unwrap();
    println!("cargo:rerun-if-changed=build_support/filter_bias.rs");
    let mut bias = String::new();
    filter_bias::write_tables(&mut bias);
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("filter_bias.rs"),
        bias,
    )
    .unwrap();
    println!("cargo:rerun-if-changed=build_support/emitter.rs");
    println!("cargo:rerun-if-changed=build_support/amplifier_bias.rs");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("amplifier_bias.rs"),
        amplifier_bias::tables(),
    )
    .unwrap();
    println!("cargo:rerun-if-changed=build_support/switching_diode.rs");
    println!("cargo:rerun-if-changed=build_support/mixer_control.rs");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("mixer_control.rs"),
        mixer_control::tables(),
    )
    .unwrap();
    println!("cargo:rerun-if-changed=build_support/noise_diodes.rs");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("noise_diodes.rs"),
        noise_diodes::tables(),
    )
    .unwrap();
    println!("cargo:rerun-if-changed=build_support/lfo_tables.rs");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("lfo_tables.rs"),
        lfo_tables::tables(),
    )
    .unwrap();
    println!("cargo:rerun-if-changed=src/pulse_width.rs");
    println!("cargo:rerun-if-changed=build_support/modulation_depth.rs");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("modulation_depth.rs"),
        modulation_depth::tables(),
    )
    .unwrap();
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("compiled_catalog.rs");
    fs::write(output, source).unwrap();
}
