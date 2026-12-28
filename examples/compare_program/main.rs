//! Compare one sustained key against a gate-aligned reference, if supplied.
mod analysis;
mod recording;
#[path = "../support/single_key.rs"]
mod single_key;

use analysis::{Profile, analyze};
use std::{
    env,
    fs::{self, File},
    io::{BufWriter, Write},
    path::Path,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn gate_frames(rate: u32, ms: u32) -> usize {
    (u64::from(rate) * u64::from(ms)).div_ceil(1000) as usize
}

fn summary(label: &str, p: &Profile) {
    println!(
        "{label},{:.3},{:.3},{:.3},{:.3},{:.3}",
        p.peak_db, p.gate_db, p.rise_ms, p.early_db, p.tail_db
    );
}

fn field(value: Option<f64>) -> String {
    value.map_or_else(String::new, |v| format!("{v:.3}"))
}

fn write_trace(path: &Path, model: &Profile, reference: Option<&Profile>) -> Result<()> {
    let mut csv = BufWriter::new(File::create_new(path)?);
    writeln!(
        csv,
        "start_ms,model_dbfs,model_centroid_hz,model_treble_db,reference_dbfs,reference_centroid_hz,reference_treble_db,relative_level_error_db,centroid_error_hz,treble_error_db"
    )?;
    for (index, m) in model.windows.iter().enumerate() {
        write!(
            csv,
            "{},{:.3},{},{}",
            m.start_ms,
            m.level_db,
            field(m.centroid_hz),
            field(m.treble_db)
        )?;
        if let Some(other) = reference {
            let r = &other.windows[index];
            let difference = |a: Option<f64>, b: Option<f64>| field(a.zip(b).map(|(x, y)| x - y));
            let level = (m.level_db > -120. && r.level_db > -120.)
                .then_some((m.level_db - model.gate_db) - (r.level_db - other.gate_db));
            writeln!(
                csv,
                ",{:.3},{},{},{},{},{}",
                r.level_db,
                field(r.centroid_hz),
                field(r.treble_db),
                field(level),
                difference(m.centroid_hz, r.centroid_hz),
                difference(m.treble_db, r.treble_db)
            )?;
        } else {
            writeln!(csv, ",,,,,,")?;
        }
    }
    csv.flush()?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    if !(4..=6).contains(&args.len()) {
        return Err(
            "Expected PROGRAM KEY GATE_MS NEW_DIRECTORY [REFERENCE.wav [GATE_START_FRAME]]".into(),
        );
    }
    let number = &args[0];
    let key = args[1].parse::<u8>()?;
    let gate_ms = args[2].parse::<u32>()?;
    if number.len() != 2
        || !number.bytes().all(|v| (b'1'..=b'8').contains(&v))
        || key > 127
        || !(100..=15000).contains(&gate_ms)
    {
        return Err("Expected JP-8 address 11–88, key 0–127 and gate 100–15000 ms".into());
    }
    let id = format!("jp-{number}");
    let out = Path::new(&args[3]);
    if out.exists() {
        return Err("Use a new directory to preserve previous measurements".into());
    }
    let start = args
        .get(5)
        .map(|arg| arg.parse::<u32>())
        .transpose()?
        .unwrap_or(0);
    let recording = args
        .get(4)
        .map(|path| recording::read(Path::new(path), gate_ms, start))
        .transpose()?;
    let rate = recording.as_ref().map_or(48_000, |r| r.rate);
    let gate = gate_frames(rate, gate_ms);
    let reference = recording
        .as_ref()
        .map(|r| analyze(&r.audio, rate, gate))
        .transpose()?;
    let audio = single_key::render(&id, key, rate, gate, rate as usize);
    let model = analyze(&audio, rate, gate)?;
    fs::create_dir_all(out)?;
    recording::write(&out.join("rf8.wav"), rate, &audio)?;
    write_trace(&out.join("trace.csv"), &model, reference.as_ref())?;
    println!(
        "{id} key {key} velocity {} gate {gate_ms} ms rate {rate} Hz reference start {start}",
        single_key::VELOCITY
    );
    println!("source,peak_dbfs,gate_dbfs,rise_ms,first_100ms_dbfs,release_1s_dbfs");
    summary("rf8", &model);
    if let Some(other) = reference.as_ref() {
        summary("reference", other);
    }
    Ok(())
}
