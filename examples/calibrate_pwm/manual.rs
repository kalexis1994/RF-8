//! Additional static targets constrain reachable widths, not slider positions.
use super::{
    Cycle, Result,
    edges::{RATE_HZ, measure},
    read_audio,
    render::{Path::Scanned, Settings, Source},
    trace,
};
use rf8::{EnvelopeCalibration, PWM_SPAN, ScanCalibration};
use std::{io::Write, path::Path};

fn median_duty(cycles: &[Cycle]) -> f64 {
    let mut widths: Vec<_> = cycles.iter().map(|cycle| cycle.duty).collect();
    widths.sort_by(f64::total_cmp);
    (widths[(widths.len() - 1) / 2] + widths[widths.len() / 2]) * 0.5
}

pub fn compare(directory: &Path, traces: &mut dyn Write) -> Result<()> {
    for take in 1..=3 {
        let file = directory.join(format!("Synth Short PWM less res {take}.wav"));
        if !file.exists() {
            continue;
        }
        let audio = read_audio(&file, RATE_HZ)?;
        let observed = measure(&audio, 261.63, 0.60)?;
        let width = median_duty(&observed);
        let command =
            ScanCalibration::pwm_code((0.5 - width) / PWM_SPAN).ok_or("Invalid manual width")?;
        let controls = Settings {
            width,
            depth: 0.,
            rate_hz: 1.,
            vibrato_semitones: 0.,
            source: Source::Manual,
        };
        let output = controls.render(EnvelopeCalibration::default(), Scanned);
        let rendered = measure(&output, 261.63, 0.60)?;
        println!(
            "Short {take}: observed {:.4} %, equivalent code {command}, rendered {:.4} %",
            100. * width,
            100. * median_duty(&rendered)
        );
        trace(traces, &format!("short-{take}"), &observed)?;
        trace(traces, &format!("manual-{take}"), &rendered)?;
    }
    Ok(())
}
