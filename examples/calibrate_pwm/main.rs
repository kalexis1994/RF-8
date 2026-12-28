//! Calibrate two isolated RF-8 patches against Legowelt's Synth PWM long series.
mod edges;
mod fit;
mod render;

use edges::{Cycle, RATE_HZ, measure};
use fit::{periodic_width, vibrato, width_recovery};
use render::{
    Path::{Continuous, Scanned},
    Settings,
};
use rf8::EnvelopeCalibration;
use std::io::Write;
use std::{error::Error, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const CARRIER_HZ: f64 = 130.813;
const END_SECONDS: f64 = 6.75;

fn read_cycles(path: &Path) -> Result<Vec<Cycle>> {
    let mut reader =
        hound::WavReader::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let spec = reader.spec();
    if spec.sample_rate != RATE_HZ as u32
        || spec.channels != 1
        || spec.bits_per_sample != 16
        || spec.sample_format != hound::SampleFormat::Int
    {
        return Err("Expected mono 16-bit PCM at 48 kHz".into());
    }
    let audio = reader
        .samples::<i16>()
        .take(7 * RATE_HZ)
        .map(|s| s.map(f32::from))
        .collect::<hound::Result<Vec<_>>>()?;
    if audio.len() != 7 * RATE_HZ {
        return Err("Expected at least seven seconds of audio".into());
    }
    Ok(measure(&audio, CARRIER_HZ, END_SECONDS)?)
}

fn describe_recovery(label: &str, cycles: &[Cycle]) -> (fit::Fit<2>, fit::Fit<4>) {
    let decay = width_recovery(cycles);
    let pitch = vibrato(cycles);
    println!(
        "{label} ({} pulses): width {:.5} - {:.5} exp(-t / {:.4} s), residual {:.3} pp | pitch {:.5} Hz, {:.3} cents peak, residual {:.3} cents",
        cycles.len(),
        decay.coefficients[0],
        decay.coefficients[1],
        decay.parameter,
        100. * decay.residual,
        pitch.parameter,
        pitch.amplitude(),
        pitch.residual
    );
    (decay, pitch)
}

fn trace(output: &mut dyn Write, label: &str, cycles: &[Cycle]) -> Result<()> {
    for c in cycles {
        writeln!(
            output,
            "{label},{:.8},{:.7},{:.5}",
            c.seconds, c.duty, c.cents
        )?;
    }
    Ok(())
}

fn calibrate_recovery(
    training: &[Cycle],
    validation: &[Cycle],
    traces: &mut dyn Write,
) -> Result<()> {
    let (decay, pitch) = describe_recovery("Long 1", training);
    let [width, span] = decay.coefficients;
    if !(0.4..0.6).contains(&width)
        || !(0.2..0.47).contains(&span)
        || !(5.0..30.).contains(&pitch.amplitude())
        || pitch.residual > 3.
        || decay.residual > 0.02
    {
        return Err("Expected a recovering pulse with sustained vibrato".into());
    }
    let mut control = Settings {
        width,
        depth: 2. * span,
        rate_hz: pitch.parameter,
        vibrato_semitones: pitch.amplitude() / 100.,
        envelope_pwm: true,
    };
    let nominal = measure(
        &control.render(EnvelopeCalibration::default(), Continuous),
        CARRIER_HZ,
        END_SECONDS,
    )?;
    let (baseline, response) = describe_recovery("RF-8 nominal", &nominal);
    control.vibrato_semitones *= pitch.amplitude() / response.amplitude();
    println!("RF-8 adjusted with ENV-1 service timing: {control:?}");
    let adjusted = measure(
        &control.render(EnvelopeCalibration::service_reference(), Continuous),
        CARRIER_HZ,
        END_SECONDS,
    )?;
    let (model, output) = describe_recovery("RF-8 adjusted", &adjusted);
    let scanned = measure(
        &control.render(EnvelopeCalibration::service_reference(), Scanned),
        CARRIER_HZ,
        END_SECONDS,
    )?;
    let (scan_model, scan_output) = describe_recovery("RF-8 scanned", &scanned);
    let (_, held_out) = describe_recovery("Long 2", validation);
    for (label, cycles) in [
        ("long-1", training),
        ("long-2", validation),
        ("nominal", &nominal),
        ("adjusted", &adjusted),
        ("scanned", &scanned),
    ] {
        trace(traces, label, cycles)?;
    }
    for (label, curve, tone) in [
        ("nominal", baseline, response),
        ("adjusted", model, output),
        ("scanned", scan_model, scan_output),
    ] {
        println!(
            "Long 2 vs {label}: recovery curve RMSE {:.3} pp, pitch rate error {:+.5} Hz, depth error {:+.3} cents",
            100. * curve.error_against(validation),
            tone.parameter - held_out.parameter,
            tone.amplitude() - held_out.amplitude()
        );
    }
    Ok(())
}

fn describe_periodic(label: &str, cycles: &[Cycle]) -> fit::Fit<3> {
    let wave = periodic_width(cycles);
    println!(
        "{label} ({} pulses): {:.5} Hz, width {:.5} +/- {:.5}, residual {:.3} pp",
        cycles.len(),
        wave.parameter,
        wave.coefficients[2],
        wave.amplitude(),
        100. * wave.residual
    );
    wave
}

fn calibrate_periodic(training: &[Cycle], traces: &mut dyn Write) -> Result<()> {
    let target = describe_periodic("Long 3", training);
    if !(0.2..0.4).contains(&target.coefficients[2])
        || !(0.1..0.25).contains(&target.amplitude())
        || target.residual > 0.02
    {
        return Err("Expected a slow periodic pulse width sweep".into());
    }
    let mut control = Settings {
        width: 0.5,
        depth: 2. * target.amplitude(),
        rate_hz: target.parameter,
        vibrato_semitones: 0.,
        envelope_pwm: false,
    };
    let baseline = measure(
        &control.render(EnvelopeCalibration::default(), Continuous),
        CARRIER_HZ,
        END_SECONDS,
    )?;
    let response = describe_periodic("RF-8 centered", &baseline);
    control.width += target.coefficients[2] - response.coefficients[2];
    control.depth *= target.amplitude() / response.amplitude();
    println!("RF-8 adjusted: {control:?}");
    let adjusted = measure(
        &control.render(EnvelopeCalibration::default(), Continuous),
        CARRIER_HZ,
        END_SECONDS,
    )?;
    describe_periodic("RF-8 adjusted", &adjusted);
    let scanned = measure(
        &control.render(EnvelopeCalibration::default(), Scanned),
        CARRIER_HZ,
        END_SECONDS,
    )?;
    describe_periodic("RF-8 scanned", &scanned);
    for (label, cycles) in [
        ("long-3", training),
        ("centered", &baseline),
        ("slow-adjusted", &adjusted),
        ("slow-scanned", &scanned),
    ] {
        trace(traces, label, cycles)?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let dir = std::env::args_os()
        .nth(1)
        .ok_or("Usage: calibrate_pwm <capture-directory> [new-trace.csv]")?;
    let read = |number| read_cycles(&Path::new(&dir).join(format!("Synth PWM long {number}.wav")));
    let captures = [read(1)?, read(2)?, read(3)?];
    let mut traces = Vec::new();
    writeln!(traces, "series,seconds,duty_fraction,pitch_cents")?;
    calibrate_recovery(&captures[0], &captures[1], &mut traces)?;
    calibrate_periodic(&captures[2], &mut traces)?;
    if let Some(path) = std::env::args_os().nth(2) {
        std::fs::File::create_new(path)?.write_all(&traces)?;
    }
    Ok(())
}
