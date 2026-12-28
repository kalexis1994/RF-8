//! Module controller sheets 11 and 36. Infer the shared nominal TR8
//! excitation from the early board service adjustment.
use super::{
    NoiseCalibration, TICK_SECONDS,
    regulator::{self, GainControl, Regulator},
};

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

    pub(super) fn broadband_gain(self) -> f64 {
        let first = Pole::tl082(FIRST_GAIN);
        // The second stage receives correlated samples from the first.
        let product = (1. - first.step) * (1. - self.bandwidth.step);
        let cascade_rms =
            first.rms() * self.bandwidth.rms() * ((1. + product) / (1. - product)).sqrt();
        cascade_rms * FIRST_GAIN * self.gain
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
    output_divider: f64,
    first_stage: Pole,
    early_pink: Pole,
    late_coupling: Pole,
    normal: Pole,
    low: Pole,
    discharge: Pole,
    pub(super) source_rms: f64,
    nominal_amps: f64,
}

impl Components {
    // R2 is before the series protection resistor R7. All four enabled
    // IC14 selectors load TP4, including their independent X-MOD branches.
    pub(super) fn connect_noise_bus(&mut self, load_ohms: f64) {
        let series = load_ohms + 1e3;
        self.output = Pole::new(1e-6 / (1. / 100e3 + 1. / series));
        self.output_divider = load_ohms / series;
    }
}

impl Default for Components {
    fn default() -> Self {
        let normal = Pole::new(NORMAL_OHMS * 68e-12);
        // Use one TR8 density for both boards. Infer late bias from the
        // service-matched NORMAL level, before coupling and OTA curvature.
        let source_rms = TARGET_RMS / EarlyPreamp::nominal().broadband_gain();
        let buffer_rms = TARGET_RMS / (normal.rms() * NORMAL_OHMS / 47e3);
        Self {
            input: Pole::new(15e3 * 1e-6),
            output: Pole::new(100e3 * 1e-6),
            output_divider: 1.,
            first_stage: Pole::tl082(FIRST_GAIN),
            early_pink: Pole::new(220e3 * 10e-9),
            late_coupling: Pole::new(47e3 * 1e-6),
            normal,
            low: Pole::new(1.8e6 * 1e-9),
            discharge: Pole::new(100e3 * 68e-12),
            source_rms,
            nominal_amps: regulator::nominal_bias_amps(buffer_rms / source_rms),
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
    source_volts: f64,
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
        let first = parts
            .first_stage
            .low_pass(&mut self.first_output, FIRST_GAIN * input);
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

    fn late(&mut self, parts: &Components, trim: GainControl, input: f64, low: bool) -> f64 {
        let buffer = self.regulator.amplify(input, parts.nominal_amps, trim);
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
        let white = excitation * profile.source_ratio * parts.source_rms;
        self.source_volts =
            (1. - profile.source_step) * self.source_volts + profile.source_step * white;
        let input = parts
            .input
            .high_pass(&mut self.input_bias, self.source_volts);
        let (selected, sample_hold) = if early {
            self.early(parts, profile.preamp, input, low)
        } else {
            let output = self.late(parts, profile.control, input, low);
            let limited = output.clamp(-12., 12.);
            (limited, limited)
        };
        let coupled = parts.output.high_pass(&mut self.output_bias, selected);
        Nodes {
            audio: super::diodes::protected_output(coupled * parts.output_divider),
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
        circuit.late(&parts, GainControl::default(), 1e-3, false);
        assert_eq!(circuit.c2, 1.);
        let normal = circuit.c96;
        assert!(normal < 0.);
        circuit.late(&parts, GainControl::default(), 0., true);
        assert!((circuit.c96 / normal - (-TICK_SECONDS / 6.8e-6).exp()).abs() < 1e-12);
        assert!(circuit.c2 < 1.);
    }
}
