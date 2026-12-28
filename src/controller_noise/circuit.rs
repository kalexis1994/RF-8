//! Module controller sheets 11 and 36. Voltages are referred to the
//! service-adjusted output so the unknown TR8 density cancels.
use super::{NoiseCalibration, TICK_SECONDS, regulator::Regulator};

const TARGET_RMS: f64 = 5. / 6.;
const NORMAL_OHMS: f64 = 1. / (1. / 100e3 + 1. / 1.8e6);
const FIRST_GAIN: f64 = -470e3 / 15e3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct EarlyPreamp {
    coupling: Pole,
    bandwidth: Pole,
    gain: f64,
}

impl EarlyPreamp {
    pub(super) fn nominal() -> Self {
        Self::new(23.5e3)
    }

    pub(super) fn new(trim_ohms: f64) -> Self {
        let input_ohms = 2.2e3 + trim_ohms;
        let gain = -470e3 / input_ohms;
        Self {
            coupling: Pole::new(input_ohms * 1e-6),
            bandwidth: Pole::tl082(gain),
            gain,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pole {
    step: f64,
}

impl Pole {
    fn tl082(inverting_gain: f64) -> Self {
        Self::new((1. - inverting_gain) / (std::f64::consts::TAU * 3e6))
    }

    fn new(seconds: f64) -> Self {
        Self {
            step: -(-TICK_SECONDS / seconds).exp_m1(),
        }
    }

    fn low_pass(self, memory: &mut f64, input: f64) -> f64 {
        *memory += self.step * (input - *memory);
        *memory
    }

    fn high_pass(self, memory: &mut f64, input: f64) -> f64 {
        input - self.low_pass(memory, input)
    }

    // RMS of a unit-variance independent sequence after a one-pole filter.
    fn rms(self) -> f64 {
        (self.step / (2. - self.step)).sqrt()
    }
}

pub(super) struct Components {
    input: Pole,
    output: Pole,
    first_stage: Pole,
    early_pink: Pole,
    late_coupling: Pole,
    normal: Pole,
    low: Pole,
    discharge: Pole,
    early_drive: f64,
    late_drive: f64,
}

impl Default for Components {
    fn default() -> Self {
        let first_stage = Pole::tl082(FIRST_GAIN);
        let nominal = EarlyPreamp::nominal();
        // The second stage receives correlated samples from the first.
        let product = (1. - first_stage.step) * (1. - nominal.bandwidth.step);
        let cascade_rms =
            first_stage.rms() * nominal.bandwidth.rms() * ((1. + product) / (1. - product)).sqrt();
        let normal = Pole::new(NORMAL_OHMS * 68e-12);
        Self {
            input: Pole::new(15e3 * 1e-6),
            output: Pole::new(100e3 * 1e-6),
            first_stage,
            early_pink: Pole::new(220e3 * 10e-9),
            late_coupling: Pole::new(47e3 * 1e-6),
            normal,
            low: Pole::new(1.8e6 * 1e-9),
            discharge: Pole::new(100e3 * 68e-12),
            early_drive: TARGET_RMS / (cascade_rms * FIRST_GAIN * nominal.gain),
            late_drive: TARGET_RMS / (normal.rms() * NORMAL_OHMS / 47e3),
        }
    }
}

#[derive(Default, Clone, Copy)]
pub(super) struct Nodes {
    pub audio: f64,
    pub sample_hold: f64,
}

#[derive(Default)]
pub(super) struct Circuit {
    input_bias: f64,
    output_bias: f64,
    first_output: f64,
    early_c86: f64,
    late_c86: f64,
    white: f64,
    pink: f64,
    c96: f64,
    c2: f64,
    regulator: Regulator,
}

impl Circuit {
    fn early(
        &mut self,
        parts: &Components,
        preamp: EarlyPreamp,
        input: f64,
        low: bool,
    ) -> (f64, f64) {
        // IC3's two inversions preserve the polarity of the excitation.
        let first = parts.first_stage.low_pass(
            &mut self.first_output,
            parts.early_drive * FIRST_GAIN * input,
        );
        let ac = preamp.coupling.high_pass(&mut self.early_c86, first);
        let white = preamp
            .bandwidth
            .low_pass(&mut self.white, preamp.gain * ac)
            .clamp(-12., 12.);
        // The early inverter runs even when TR4 is open. TR7 always sees white.
        let pink = parts
            .early_pink
            .low_pass(&mut self.pink, -220e3 / 10e3 * white);
        (if low { pink.clamp(-12., 12.) } else { white }, white)
    }

    fn late(&mut self, parts: &Components, input: f64, low: bool) -> f64 {
        let buffer = self.regulator.amplify(parts.late_drive * input);
        let current = -parts.late_coupling.high_pass(&mut self.late_c86, buffer) / 47e3;
        // TR4 opens the C2 branch in NORMAL. R31 stays across C96 in LOW.
        if low {
            parts.discharge.low_pass(&mut self.c96, 0.);
            parts.low.low_pass(&mut self.c2, current * 1.8e6)
        } else {
            parts.normal.low_pass(&mut self.c96, current * NORMAL_OHMS)
        }
    }

    pub(super) fn tick(
        &mut self,
        parts: &Components,
        profile: NoiseCalibration,
        excitation: f64,
        early: bool,
        low: bool,
    ) -> Nodes {
        let input = parts
            .input
            .high_pass(&mut self.input_bias, excitation * profile.source_ratio);
        let (selected, sample_hold) = if early {
            self.early(parts, profile.preamp, input, low)
        } else {
            let output = self.late(parts, input, low);
            let limited = output.clamp(-12., 12.);
            (limited, limited)
        };
        let coupled = parts.output.high_pass(&mut self.output_bias, selected);
        Nodes {
            audio: super::diodes::protected_output(coupled),
            sample_hold,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_feedback_networks_have_the_service_sheet_corners() {
        let parts = Components::default();
        for (pole, corner_hz) in [(parts.early_pink, 72.343), (parts.low, 88.419)] {
            let mut state = 0.;
            let mut input_power = 0.;
            let mut output_power = 0.;
            let period = 1. / (corner_hz * TICK_SECONDS);
            for tick in 0..(period * 40.).round() as usize {
                let input = (std::f64::consts::TAU * tick as f64 / period).sin();
                let output = pole.low_pass(&mut state, input);
                if tick as f64 >= 10. * period {
                    input_power += input * input;
                    output_power += output * output;
                }
            }
            let db = 10. * (output_power / input_power).log10();
            println!("{corner_hz} Hz, {db:.5} dB");
            assert!((db + 3.0103).abs() < 0.001);
        }
    }

    #[test]
    fn range_switch_leaves_c2_isolated_and_discharges_c96() {
        let parts = Components::default();
        let mut circuit = Circuit {
            c2: 1.,
            ..Default::default()
        };
        circuit.late(&parts, 1., false);
        assert_eq!(circuit.c2, 1.);
        let normal = circuit.c96;
        assert!(normal < 0.);
        circuit.late(&parts, 0., true);
        assert!((circuit.c96 / normal - (-TICK_SECONDS / 6.8e-6).exp()).abs() < 1e-12);
        assert!(circuit.c2 < 1.);
    }
}
