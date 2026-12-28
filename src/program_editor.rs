//! Controller surfaces show the destination of the snapshot being named in PLAY.
use crate::program_memory;
use rackforge_program_api::{
    PROGRAM_EDITOR_SCHEMA_VERSION, ProgramDocument, ProgramEditorChoice, ProgramEditorField,
    ProgramEditorFieldKind, ProgramEditorPage, ProgramEditorValue, ProgramEditorView,
};

pub fn view(bytes: &[u8], output: &mut [u8]) -> Option<usize> {
    let document: ProgramDocument = serde_json::from_slice(bytes).ok()?;
    program_memory::settings(&document)?;
    let number = document.id.strip_prefix("user-")?;
    let editor = ProgramEditorView {
        schema_version: PROGRAM_EDITOR_SCHEMA_VERSION,
        title: "RF-8 program".into(),
        pages: vec![ProgramEditorPage {
            id: "program".into(),
            label: "Patch memory".into(),
            detail: "Edit the sound on the instrument panel before pressing WRITE.".into(),
            enabled: true,
            pages: vec![],
            fields: vec![ProgramEditorField {
                id: "destination".into(),
                label: "Destination".into(),
                detail: "The bender and momentary pad return to rest on recall.".into(),
                value: ProgramEditorValue::Choice(document.id.clone()),
                kind: ProgramEditorFieldKind::Choice {
                    options: vec![ProgramEditorChoice {
                        value: document.id.clone(),
                        label: format!("User {number}"),
                        detail: None,
                    }],
                },
                live_preview: false,
            }],
        }],
    };
    editor.validate().ok()?;
    let bytes = serde_json::to_vec(&editor).ok()?;
    output.get_mut(..bytes.len())?.copy_from_slice(&bytes);
    Some(bytes.len())
}
