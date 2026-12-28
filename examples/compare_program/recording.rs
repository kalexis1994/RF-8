//! Read the left or mono channel at its native rate. Preserve raw gain.
use super::Result;
use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use std::{fs::File, io::BufWriter, path::Path};

pub struct Recording {
    pub rate: u32,
    pub audio: Vec<f32>,
}

pub fn read(path: &Path, gate_ms: u32, start_frame: u32) -> Result<Recording> {
    let mut reader = WavReader::open(path)?;
    let spec = reader.spec();
    let rate = spec.sample_rate;
    if !(32_000..=192_000).contains(&rate) || !(1..=2).contains(&spec.channels) {
        return Err("Expected a mono or stereo WAV at 32–192 kHz".into());
    }
    let count = super::gate_frames(rate, gate_ms) + rate as usize;
    if start_frame as u64 + count as u64 > u64::from(reader.duration()) {
        return Err("Capture needs the entire gate and one second after release".into());
    }
    reader.seek(start_frame)?;
    let stride = usize::from(spec.channels);
    let audio: Vec<f32> = match spec.sample_format {
        SampleFormat::Float => reader
            .samples::<f32>()
            .step_by(stride)
            .take(count)
            .collect::<hound::Result<_>>()?,
        SampleFormat::Int => {
            let scale = 2f32.powi(i32::from(spec.bits_per_sample) - 1);
            reader
                .samples::<i32>()
                .step_by(stride)
                .take(count)
                .map(|sample| sample.map(|v| v as f32 / scale))
                .collect::<hound::Result<_>>()?
        }
    };
    if audio.len() != count || !audio.iter().all(|v| v.is_finite()) {
        return Err("Truncated or non-finite reference".into());
    }
    if audio.iter().any(|v| v.abs() >= 0.9999) {
        eprintln!("Warning: near full scale. Inspect reference for clipping.");
    }
    Ok(Recording { rate, audio })
}

pub fn write(path: &Path, rate: u32, audio: &[f32]) -> Result<()> {
    let spec = WavSpec {
        channels: 1,
        sample_rate: rate,
        bits_per_sample: 32,
        sample_format: SampleFormat::Float,
    };
    let mut writer = WavWriter::new(BufWriter::new(File::create_new(path)?), spec)?;
    for &v in audio {
        writer.write_sample(v)?;
    }
    writer.finalize()?;
    Ok(())
}
