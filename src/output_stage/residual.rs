//! Optional connector-referred noise. The owner reading includes the
//! recording chain. It cannot identify a particular internal noise source.
use super::{Jack, Loads, line_divider};
use crate::white_noise::WhiteNoise;
use std::f64::consts::PI;

pub(super) struct Reference {
    poles: [f64; 2],
    scale: f64,
    mix_rms: f64,
    balanced_rms: f64,
}

impl Reference {
    pub fn new(loads: &Loads, rate: f32) -> Self {
        // Cascaded bilinear high-pass and low-pass. Normalize the two-pole
        // impulse energy for unit variance with a (1 - z^-2) numerator.
        let rate = f64::from(rate);
        let pole = |hz: f64| {
            let g = (PI * hz / rate).tan();
            (1. - g) / (1. + g)
        };
        let high = pole(20.);
        let low = pole(20e3_f64.min(0.45 * rate));
        let scale = (0.5 * (1. - high * low)).sqrt();
        // LynxTWO professional mode, full-scale sine at +20 dBu.
        let rms = |dbfs: f64| 0.775 * 10f64.powf((dbfs + 20.) / 20.);
        Self {
            poles: [high + low, -high * low],
            scale,
            mix_rms: rms(-77.) * loads.line / line_divider(12e3, false),
            balanced_rms: rms(-80.) * loads.xlr_divider / (24e3 / (24e3 + 660.)),
        }
    }
}

#[derive(Default)]
struct Band {
    source: WhiteNoise,
    input: [f64; 2],
    output: [f64; 2],
}

impl Band {
    fn next(&mut self, increment: u64, reference: &Reference) -> f64 {
        let input = self.source.next(increment);
        let value = reference.scale * (input - self.input[1])
            + reference.poles[0] * self.output[0]
            + reference.poles[1] * self.output[1];
        self.input = [input, self.input[0]];
        self.output = [value, self.output[0]];
        value
    }
}

#[derive(Default)]
pub(super) struct Noise {
    mix: Band,
    balanced: Band,
}

impl Noise {
    pub fn sample(&mut self, jack: Jack, reference: Option<&Reference>) -> f32 {
        let Some(reference) = reference else {
            return 0.;
        };
        // Advance both streams even while monitoring another connector.
        let mix = self.mix.next(0xa24b_aed4_963e_e407, reference);
        let balanced = self.balanced.next(0x9fb2_1c65_1e98_df25, reference);
        match jack {
            Jack::Mix => (mix * reference.mix_rms) as f32,
            Jack::Balanced => (balanced * reference.balanced_rms) as f32,
            Jack::Line | Jack::Phones => 0.,
        }
    }
}
