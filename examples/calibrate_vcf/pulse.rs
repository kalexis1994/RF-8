//! Static cross-check. Remove the harmonic envelope of a pulse with measured duty.
use super::{
    Result,
    fit::Sweep,
    linear_response::analog_response,
    render,
    spectrum::{read_audio, rms},
};
use std::{
    f64::consts::{PI, TAU},
    io::Write,
    path::Path,
};
#[path = "../calibrate_pwm/edges.rs"]
mod edges;

const PARTIALS: usize = 30;

struct Pulse {
    duty: f64,
    pitch: f64,
    harmonics: [f64; PARTIALS],
}

impl Pulse {
    fn measure(audio: &[f32]) -> Result<Self> {
        let cycles = edges::measure(audio, 261.63, 0.6)?;
        if cycles.iter().any(|c| c.cents.abs() > 50.) {
            return Err("Unstable pulse carrier".into());
        }
        let mut widths: Vec<_> = cycles.iter().map(|c| c.duty).collect();
        widths.sort_by(f64::total_cmp);
        let duty = (widths[widths.len() / 2] + widths[(widths.len() - 1) / 2]) * 0.5;
        if widths[9 * widths.len() / 10] - widths[widths.len() / 10] > 0.01 {
            return Err("Expected static pulse width".into());
        }
        let pitch =
            (cycles.len() - 1) as f64 / (cycles.last().unwrap().seconds - cycles[0].seconds);
        let samples = &audio[edges::RATE_HZ / 10..edges::RATE_HZ / 2];
        let window: Vec<_> = samples
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                f64::from(v) * (0.5 - 0.5 * (TAU * i as f64 / (samples.len() - 1) as f64).cos())
            })
            .collect();
        let harmonics = std::array::from_fn(|h| {
            let omega = TAU * pitch * (h + 1) as f64 / edges::RATE_HZ as f64;
            let (mut real, mut imag) = (0., 0.);
            for (i, &v) in window.iter().enumerate() {
                let (sine, cosine) = (omega * i as f64).sin_cos();
                real += v * cosine;
                imag += v * sine;
            }
            20. * (4. * real.hypot(imag) / window.len() as f64)
                .max(1e-9)
                .log10()
        });
        Ok(Self {
            duty,
            pitch,
            harmonics,
        })
    }
    fn reliable(&self, h: usize) -> bool {
        (PI * self.duty * h as f64).sin().abs() > 0.30 && self.harmonics[h - 1] > -83.
    }

    fn fit_error(&self, sweep: Sweep) -> f64 {
        let mut errors = Vec::new();
        for h in (1..=PARTIALS).filter(|&h| self.reliable(h)) {
            let index = h as f64;
            let pulse = 20. * ((PI * index * self.duty).sin().abs() / index).log10();
            let response = analog_response(
                self.pitch * index,
                sweep.pole_hz,
                0.,
                sweep.feedback,
                sweep.steep,
            );
            errors.push(self.harmonics[h - 1] - pulse - response.db());
        }
        remove_level(&mut errors);
        rms(&errors)
    }

    fn fit(&self, steep: bool) -> Sweep {
        // Search the late controller's discrete cutoff codes. HPF stays open.
        let mut best = (
            f64::INFINITY,
            Sweep {
                steep,
                follow: false,
                pole_hz: 442.,
                span_octaves: 0.,
                decay_seconds: 0.5,
                feedback: 0.,
                tracking: 0.,
            },
        );
        for code in 0..=255 {
            let pole_hz = 442. * 500f64.powf(f64::from(code) / 255. - 0.4);
            for i in 0..=100 {
                let trial = Sweep {
                    pole_hz,
                    feedback: 3.83 * f64::from(i) / 100.,
                    ..best.1
                };
                let score = self.fit_error(trial);
                if score < best.0 {
                    best = (score, trial);
                }
            }
        }
        best.1
    }
}

fn remove_level(values: &mut [f64]) {
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    for value in values {
        *value -= mean;
    }
}

pub fn compare(root: &Path) -> Result<Vec<u8>> {
    let mut pulses = Vec::new();
    for take in 1..=3 {
        let file = root.join(format!("Synth Short PWM less res {take}.wav"));
        let reference = Pulse::measure(&read_audio(&file, edges::RATE_HZ, edges::RATE_HZ)?)?;
        if (1..=PARTIALS).filter(|&h| reference.reliable(h)).count() < 10 {
            return Err("Insufficient usable pulse harmonics".into());
        }
        pulses.push(reference);
    }
    let mut csv = Vec::new();
    writeln!(
        csv,
        "db_per_octave,take,role,harmonic,recorded_duty,rendered_duty,recorded_dbfs,rendered_dbfs,shape_error_db"
    )?;
    for steep in [false, true] {
        let fit = pulses[1].fit(steep);
        let slope = if steep { 24 } else { 12 };
        println!(
            "Static {slope} dB/oct: pole {:.1} Hz, feedback {:.3}, cutoff {:.6}, resonance {:.6}",
            fit.pole_hz,
            fit.feedback,
            render::panel(fit)[0].1,
            render::panel(fit)[1].1
        );
        for (i, pulse) in pulses.iter().enumerate() {
            let role = if i == 1 { "fit" } else { "check" };
            let take = i + 1;
            let output = Pulse::measure(&render::render_pulse(fit, pulse.duty))?;
            let used: Vec<_> = (1..=PARTIALS).filter(|&h| pulse.reliable(h)).collect();
            let mut errors: Vec<_> = used
                .iter()
                .map(|&h| pulse.harmonics[h - 1] - output.harmonics[h - 1])
                .collect();
            remove_level(&mut errors);
            println!(
                "Pulse {take} ({role}) {:.3}% duty, {} partials, linear {:.3}, RF-8 {:.3} dB RMS",
                pulse.duty * 100.,
                used.len(),
                pulse.fit_error(fit),
                rms(&errors)
            );
            for (h, error) in used.into_iter().zip(errors) {
                writeln!(
                    csv,
                    "{slope},{take},{role},{h},{:.6},{:.6},{:.4},{:.4},{error:.4}",
                    pulse.duty,
                    output.duty,
                    pulse.harmonics[h - 1],
                    output.harmonics[h - 1]
                )?;
            }
        }
    }
    Ok(csv)
}
