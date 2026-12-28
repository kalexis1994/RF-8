//! Screen short mono WAVs for candidate calibration regions. No MIDI required.
mod periodicity;
mod region;
mod spectrum;

use hound::{SampleFormat, WavReader};
use periodicity::PeriodMeter;
use std::{env, fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn db(value: f64) -> f64 {
    20. * value.max(1e-6).log10()
}

fn analyze(path: &Path) -> Result<()> {
    let mut reader = WavReader::open(path)?;
    let spec = reader.spec();
    let rate = spec.sample_rate as usize;
    if spec.channels != 1
        || !(32_000..=96000).contains(&rate)
        || !(rate / 5..=rate * 60).contains(&(reader.duration() as usize))
    {
        return Err("Expected 0.2 to 60 seconds of mono audio at 32–96 kHz".into());
    }
    let audio: Vec<f64> = match spec.sample_format {
        SampleFormat::Int => {
            let scale = 2_f64.powi(i32::from(spec.bits_per_sample) - 1);
            reader
                .samples::<i32>()
                .map(|v| v.map(|x| f64::from(x) / scale))
                .collect::<hound::Result<_>>()?
        }
        SampleFormat::Float => reader
            .samples::<f32>()
            .map(|v| v.map(f64::from))
            .collect::<hound::Result<_>>()?,
    };
    if audio.iter().any(|s| !s.is_finite()) {
        return Err("Non-finite input".into());
    }
    let file = path
        .file_name()
        .unwrap()
        .to_string_lossy()
        .replace('"', "\"\"");
    let peak = audio.iter().map(|s| s.abs()).fold(0., f64::max);
    let near_rail = audio.iter().filter(|v| v.abs() >= 0.9999).count();
    let envelope: Vec<f64> = audio
        .chunks_exact(rate / 200)
        .map(|chunk| (chunk.iter().map(|s| s * s).sum::<f64>() / chunk.len() as f64).sqrt())
        .collect();
    let max_level = envelope.iter().copied().fold(0., f64::max);
    let threshold = (max_level * 0.0316227766).max(1e-6);
    let rise = |fraction: f64| {
        envelope
            .iter()
            .position(|&x| x >= fraction * max_level)
            .unwrap()
    };
    let rise_ms = (rise(0.9) - rise(0.1)) as f64 * (rate / 200) as f64 * 1000. / rate as f64;
    let window = rate * 3 / 20;
    let hop = rate / 20;
    let mut meter = PeriodMeter::new(rate, window);
    let frames: Vec<_> = audio
        .windows(window)
        .step_by(hop)
        .map(|chunk| meter.analyze(chunk))
        .collect();
    let active = frames
        .iter()
        .filter(|v| v.level >= threshold)
        .count()
        .max(1);
    let good = frames
        .iter()
        .filter(|v| region::usable(v, threshold))
        .count();
    let region = region::select(&frames, threshold);
    let start = region.start * hop;
    let length = if region.count > 0 {
        window + (region.count - 1) * hop
    } else {
        0
    };
    let duration = audio.len() as f64 / rate as f64;
    let fraction = good as f64 / active as f64;
    let head = db(envelope[0]) - db(max_level);
    let tail = db(*envelope.last().unwrap()) - db(max_level);
    print!(
        "\"{file}\",{rate},{duration:.3},{:.2},{near_rail},{rise_ms:.1},{head:.1},{tail:.1},{fraction:.3}",
        db(peak)
    );
    if length == 0 {
        println!(",,,,,,,,,,,,false");
        return Ok(());
    }
    let segment = &audio[start..start + length];
    let hz = region.median_hz;
    let spectral = spectrum::describe(segment, rate, hz);
    let match_score = frames[region.start..region.start + region.count]
        .iter()
        .map(|f| f.similarity)
        .sum::<f64>()
        / region.count as f64;
    // Screen for a sustained, strongly periodic segment. These are selection
    // criteria for the archive, never hardware tolerances.
    let candidate = length >= 2 * rate
        && fraction >= 0.90
        && match_score >= 0.97
        && region.span_cents <= 15.
        && spectral.fundamental_share_db >= -12.
        && spectral.harmonic_share >= 0.95
        && near_rail == 0;
    println!(
        ",{:.3},{:.3},{hz:.3},{:.2},{match_score:.4},{:.4},{:.2},{:.2},{:.2},{:.1},{:.1},{candidate}",
        start as f64 / rate as f64,
        length as f64 / rate as f64,
        region.span_cents,
        spectral.harmonic_share,
        spectral.fundamental_share_db,
        spectral.second_db,
        spectral.third_db,
        spectral.centroid_hz,
        spectral.high_share_db
    );
    Ok(())
}

fn main() -> Result<()> {
    let folder = env::args_os()
        .nth(1)
        .ok_or("Expected a directory of mono WAV clips")?;
    let mut files = Vec::new();
    for entry in fs::read_dir(folder)? {
        let item = entry?;
        if item.file_type()?.is_file()
            && item
                .path()
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("wav"))
        {
            files.push(item.path());
        }
    }
    if files.is_empty() {
        return Err("No WAV files found".into());
    }
    files.sort();
    println!(
        "file,rate_hz,duration_s,peak_dbfs,near_rail_samples,rise_ms,head_relative_db,tail_relative_db,periodic_fraction,start_s,region_s,period_hz,span_cents,similarity,harmonic_share,fundamental_share_db,h2_db,h3_db,centroid_hz,treble_db,candidate"
    );
    for path in files {
        analyze(&path).map_err(|e| format!("{} — {e}", path.display()))?;
    }
    Ok(())
}
