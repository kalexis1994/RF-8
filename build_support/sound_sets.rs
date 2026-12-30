//! Compile RF-8 voices separately from the historical patch sheets.
use serde_json::Value;

pub fn programs(catalog: &[Value]) -> Value {
    let (sheets, additions) = catalog.split_at(64);
    let mut voices = crate::factory::programs(sheets);
    let mut remaining = additions.iter();
    for bank in ["radio", "screen", "workshop", "modern"] {
        let file = crate::read_json(&format!("programs/{bank}.json"));
        let patches = file.as_object().expect("Expected a bank of patches");
        assert_eq!(patches.len(), 8);
        for slot in 1..=8 {
            let id = format!("{bank}-{slot:02}");
            let entry = remaining.next().expect("Missing patch in catalog");
            assert_eq!(entry["id"], id);
            assert_eq!(entry["bank"], bank);
            assert_eq!(entry["order"], voices.as_object().unwrap().len());
            let mut settings = patches[&id].clone();
            settings["control-path"] = Value::from(1);
            voices[id] = settings;
        }
    }
    assert!(remaining.next().is_none());
    voices
}
