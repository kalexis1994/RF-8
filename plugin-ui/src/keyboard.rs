//! Split-point selector using the original five-octave keyboard span.
use std::fmt::Write;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn split_note(key: u8) -> String {
    let notes = [
        "C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B",
    ];
    format!(
        "{}{}",
        notes[usize::from(key % 12)],
        i16::from(key / 12) - 1
    )
}

pub fn render() -> String {
    let mut keyboard = include_str!("../art/keyboard.html").to_owned();
    let mut white = String::new();
    let mut black = String::new();
    let mut cursor = 0;
    for key in 36..=96 {
        if matches!(key % 12, 1 | 3 | 6 | 8 | 10) {
            write!(
                black,
                r#"<rect data-key="{key}" class="black" x="{}" width="12" height="46" rx="2"/>"#,
                cursor - 6
            )
            .unwrap();
        } else {
            write!(white,r#"<rect data-key="{key}" class="white" x="{cursor}" width="19" height="72" rx="2"/>"#).unwrap();
            cursor += 20;
        }
    }
    write!(keyboard, "{white}{black}</svg></div></div>").unwrap();
    keyboard
}
