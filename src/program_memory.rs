//! RackForge owns persistence. Only validated, numbered user slots enter this catalog.
use crate::{parameters::*, patch_state};
use rackforge_program_api::{
    PROGRAM_EDIT_SCHEMA_VERSION, PROGRAM_SCHEMA_VERSION, PreparedProgram, ProgramDocument,
    ProgramEditRequest,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const PLUGIN: &str = "org.rackforge.rf-8";
const CATALOG: &str = include_str!("../package/metadata/presets.json");
const SLOTS: u8 = 64;

#[derive(Default)]
pub struct Library(BTreeMap<u8, (String, Parameters)>);

fn slot(id: &str) -> Option<u8> {
    let number = id.strip_prefix("user-")?;
    let index = number.parse().ok()?;
    (number.len() == 2
        && number.bytes().all(|b| b.is_ascii_digit())
        && (1..=SLOTS).contains(&index))
    .then_some(index)
}

pub(super) fn settings(document: &ProgramDocument) -> Option<Parameters> {
    document.validate().ok()?;
    slot(&document.id)?;
    if document.plugin_id != PLUGIN
        || document.payload_version != 1
        || document.name.trim().is_empty()
        || document.name.chars().count() > 64
    {
        return None;
    }
    let bytes: Vec<u8> = serde_json::from_value(document.payload.get("state")?.clone()).ok()?;
    if u32::from(*bytes.get(3)?) != document.plugin_state_version {
        return None;
    }
    patch_state::decode(&bytes)
}

fn envelope(document: ProgramDocument) -> Option<PreparedProgram> {
    let prepared = PreparedProgram {
        schema_version: PROGRAM_EDIT_SCHEMA_VERSION,
        storage_path: format!("programs/{}.rackforge-program.json", document.id),
        preview_sound_id: format!("custom.{}", document.id),
        document,
        artifacts: Vec::new(),
    };
    prepared.validate().ok()?;
    Some(prepared)
}

fn validated(bytes: &[u8]) -> Option<(ProgramDocument, Parameters)> {
    let prepared: PreparedProgram = serde_json::from_slice(bytes).ok()?;
    let values = settings(&prepared.document)?;
    if prepared != envelope(prepared.document.clone())? {
        return None;
    }
    Some((prepared.document, values))
}

fn write(bytes: Vec<u8>, output: &mut [u8]) -> Option<usize> {
    output.get_mut(..bytes.len())?.copy_from_slice(&bytes);
    Some(bytes.len())
}

pub fn prepare(bytes: &[u8], output: &mut [u8]) -> Option<usize> {
    let document = serde_json::from_slice(bytes).ok()?;
    settings(&document)?;
    write(serde_json::to_vec(&envelope(document)?).ok()?, output)
}

pub fn preview(bytes: &[u8]) -> Option<Parameters> {
    validated(bytes).map(|(_, parameters)| parameters)
}

impl Library {
    pub fn recall(&self, id: &str) -> Option<Parameters> {
        let index = slot(id.strip_prefix("custom.")?)?;
        Some(self.0.get(&index)?.1)
    }

    pub fn begin(&self, panel: &Parameters, request: &[u8], output: &mut [u8]) -> Option<usize> {
        let request: ProgramEditRequest = serde_json::from_slice(request).ok()?;
        request.validate().ok()?;
        let free = || (1..=SLOTS).find(|key| !self.0.contains_key(key));
        let (index, name, values) = match request.program_id.as_deref() {
            None => (free()?, "New program".to_owned(), panel),
            Some(id) if id.starts_with("custom.") => {
                let index = slot(id.strip_prefix("custom.")?)?;
                (index, self.0.get(&index)?.0.clone(), panel)
            }
            Some(id) => {
                let (_, values) = FACTORY_PROGRAMS.iter().find(|(key, _)| *key == id)?;
                let catalog: Value = serde_json::from_str(CATALOG).ok()?;
                let preset = catalog["presets"]
                    .as_array()?
                    .iter()
                    .find(|p| p["id"] == id)?;
                (free()?, preset["name"].as_str()?.to_owned(), values)
            }
        };
        let mut bytes = vec![0; 4 + PARAMETER_COUNT * 4];
        patch_state::encode(values, &mut bytes)?;
        let document = ProgramDocument {
            schema_version: PROGRAM_SCHEMA_VERSION,
            id: format!("user-{index:02}"),
            name,
            plugin_id: PLUGIN.to_owned(),
            plugin_version: env!("CARGO_PKG_VERSION").to_owned(),
            plugin_state_version: bytes[3].into(),
            payload_version: 1,
            category: None,
            tags: vec!["user".to_owned()],
            payload: json!({"state":bytes}),
        };
        write(serde_json::to_vec(&envelope(document)?).ok()?, output)
    }

    pub fn install(&mut self, bytes: &[u8]) -> bool {
        let Some((document, values)) = validated(bytes) else {
            return false;
        };
        let Some(index) = slot(&document.id) else {
            return false;
        };
        self.0.insert(index, (document.name, values));
        true
    }

    pub fn catalog(&self, output: &mut [u8]) -> Option<usize> {
        let mut catalog: Value = serde_json::from_str(CATALOG).ok()?;
        let presets = catalog["presets"].as_array_mut()?;
        for (index, (name, _)) in &self.0 {
            presets.push(json!({
                "id":format!("custom.user-{index:02}"), "name":name, "bank":"user",
                "order":1000 + u32::from(*index), "tags":["user"], "editable":true
            }));
        }
        write(serde_json::to_vec(&catalog).ok()?, output)
    }
}
