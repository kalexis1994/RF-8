//! Fit the outer SawFiltered notes and test one common patch at MIDI 60.
mod fit;
#[path = "../../src/filter/linear_response.rs"]
mod linear_response;
mod pulse;
mod render;
mod spectrum;

use fit::{Sweep, estimate};
use spectrum::*;
use std::{error::Error, io::Write, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn compare(sweep: Sweep, reference: &Spectrum, output: &mut Vec<u8>) -> Result<()> {
    let note = reference.note;
    let rendered = note.measure(&render::render(sweep, note))?;
    let mut observed = reference.levels.clone();
    let mut simulated = rendered.levels.clone();
    let mut shape_error = observed
        .iter()
        .zip(&simulated)
        .map(|(a, b)| a - b)
        .collect::<Vec<_>>();
    for frame in shape_error.chunks_exact_mut(note.partials) {
        let mean = frame.iter().sum::<f64>() / note.partials as f64;
        for level in frame {
            *level -= mean;
        }
    }
    center(&mut observed, note.partials);
    center(&mut simulated, note.partials);
    let errors = observed
        .iter()
        .zip(&simulated)
        .map(|(a, b)| a - b)
        .collect::<Vec<_>>();
    let slope = if sweep.steep { 24 } else { 12 };
    let role = if note.take == MIDDLE.take {
        "check"
    } else {
        "fit"
    };
    println!(
        "{slope} dB/oct take {} ({role}): static baseline {:.4}, linear {:.4}, RF-8 {:.4}, level-matched spectrum {:.4} dB RMS",
        note.take,
        rms(&observed),
        sweep.residual(reference),
        rms(&errors),
        rms(&shape_error)
    );
    for i in 0..errors.len() {
        let frame = i / note.partials;
        let time = seconds(frame);
        writeln!(
            output,
            "{slope},{},{role},{time:.1},{},{:.3},{:.3},{:.3},{:.4},{:.4},{:.4},{:.4},{:.4}",
            note.take,
            i % note.partials + 1,
            reference.pitches[frame],
            rendered.pitches[frame],
            sweep.pole(note, time),
            reference.levels[i],
            rendered.levels[i],
            observed[i],
            simulated[i],
            errors[i]
        )?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1).peekable();
    let static_test = args.peek().is_some_and(|v| v == "--pulse");
    if static_test {
        args.next();
    }
    let dir = args
        .next()
        .ok_or("Usage: calibrate_vcf [--pulse] <capture-directory> [new-trace.csv]")?;
    let root = Path::new(&dir);
    let output = if static_test {
        pulse::compare(root)?
    } else {
        compare_saws(root)?
    };
    if let Some(path) = args.next() {
        std::fs::File::create_new(path)?.write_all(&output)?;
    }
    Ok(())
}
fn compare_saws(root: &Path) -> Result<Vec<u8>> {
    let (low, high, middle) = (LOW.read(root)?, HIGH.read(root)?, MIDDLE.read(root)?);
    let training = [&low, &high];
    let mut output = Vec::new();
    writeln!(
        output,
        "db_per_octave,take,role,seconds,harmonic,recorded_hz,rendered_hz,estimated_pole_hz,recorded_dbfs,rendered_dbfs,recorded_motion_db,rendered_motion_db,motion_error_db"
    )?;
    for steep in [false, true] {
        let choices = [false, true].map(|follow| {
            let fit = estimate(training, steep, follow);
            println!("Training RMS {:.4} dB: {fit:?}", fit.score(training));
            fit
        });
        let selected = choices
            .into_iter()
            .min_by(|a, b| a.score(training).total_cmp(&b.score(training)))
            .unwrap();
        println!(
            "Panel [cutoff, resonance, tracking, ENV depth, decay, key follow] {:?}",
            render::panel(selected).map(|(_, v)| v)
        );
        for reference in [training[0], training[1], &middle] {
            compare(selected, reference, &mut output)?;
        }
    }
    Ok(output)
}
