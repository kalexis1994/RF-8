//! Reproducible, centered sensitivity study. These are synthetic ranks,
//! independent of note number, allocation history and the voice trim bank.
use super::transconductance::DifferentialPair;

#[derive(Clone, Copy)]
pub(super) struct Variation {
    pub tune_cents: f64,
    pub width: f64,
    pub tracking: f64,
    pub highpass: f64,
    pub feedback: f64,
    pub capacitance: [f64; 4],
    pub pair_scale: [f64; 4],
    pub imbalance: [f64; 4],
}

const fn bank() -> [Variation; 8] {
    let ranks = [
        [-7., 3., 1., -5., 7., -1., 5., -3.],
        [1., -5., 5., -3., -1., 7., -7., 3.],
        [-3., 5., 7., -1., 1., -7., -5., 3.],
        [5., -1., -7., 1., 3., -5., -3., 7.],
        [-1., 7., -5., 3., -7., 1., 5., -3.],
    ];
    let mut voices = [Variation {
        tune_cents: 0.,
        width: 0.,
        tracking: 0.,
        highpass: 0.,
        feedback: 0.,
        capacitance: [0.; 4],
        pair_scale: [0.; 4],
        imbalance: [0.; 4],
    }; 8];
    let mut index = 0;
    while index < 8 {
        let voice = &mut voices[index];
        voice.tune_cents = ranks[0][index] * 5. / 7.;
        voice.width = ranks[1][index] * 0.003 / 7.;
        voice.tracking = ranks[2][index] * 0.003 / 7.;
        voice.highpass = ranks[3][index] * 0.02 / 7.;
        voice.feedback = ranks[4][index] * 0.01 / 7.;
        let mut pole = 0;
        while pole < 4 {
            voice.capacitance[pole] = ranks[pole][(index + 3) % 8] * 0.01 / 7.;
            voice.pair_scale[pole] = ranks[pole + 1][(index + 5) % 8] * 0.02 / 7.;
            voice.imbalance[pole] = ranks[4 - pole][(index + 2) % 8] * 0.01 / 7.;
            pole += 1;
        }
        index += 1;
    }
    voices
}

pub(super) static VOICES: [Variation; 8] = bank();

impl Variation {
    pub fn apply(&self, amount: f64, steps: &mut [f64; 4], pairs: &mut [DifferentialPair; 4]) {
        for pole in 0..4 {
            steps[pole] /= 1. + amount * self.capacitance[pole];
            pairs[pole].scale *= 1. + amount * self.pair_scale[pole];
            pairs[pole].imbalance += amount * self.imbalance[pole];
        }
    }
}
