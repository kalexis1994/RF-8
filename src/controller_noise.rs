//! Late module controller, p. 36. TR4 and TR5 switch the feedback of IC4.
//! One continuously running generator feeds each group of four voices.
#[derive(Clone, Copy)]
struct FeedbackBranch {
    retained: f64,
    excitation: f64,
}

impl FeedbackBranch {
    fn new(seconds: f64, resistance: f64, capacitance: f64) -> Self {
        let time_constant = resistance * capacitance;
        let retained = (-seconds / time_constant).exp();
        // Integrated white current over one step of a first-order RC.
        // Section 24 gives 5 Vpp for dense peaks. Assume +/-3 sigma.
        let rms =
            (5. / 6.) * (resistance / NORMAL_OHMS) * (NORMAL_OHMS * 68e-12 / time_constant).sqrt();
        Self {
            retained,
            excitation: rms * (1. - retained * retained).sqrt(),
        }
    }
    fn advance(self, state: &mut f64, innovation: f64) {
        *state = *state * self.retained + innovation * self.excitation;
    }
}

const NORMAL_OHMS: f64 = 1. / (1. / 100e3 + 1. / 1.8e6);
pub struct NoiseCoefficients {
    normal: FeedbackBranch,
    low: FeedbackBranch,
    input_coupling: f64,
    output_coupling: f64,
}
impl NoiseCoefficients {
    pub fn new(sample_rate_hz: f32) -> Self {
        let seconds = 1. / f64::from(sample_rate_hz);
        Self {
            normal: FeedbackBranch::new(seconds, NORMAL_OHMS, 68e-12),
            low: FeedbackBranch::new(seconds, 1.8e6, 1e-9),
            input_coupling: 1. - (-seconds / (47e3 * 1e-6)).exp(),
            output_coupling: 1. - (-seconds / (100e3 * 1e-6)).exp(),
        }
    }
}

#[derive(Default)]
pub struct ControllerNoise {
    random_state: u32,
    normal: f64,
    low: f64,
    input_bias: f64,
    output_bias: f64,
}
impl ControllerNoise {
    /// IC4 pin 1 reaches the TR7 sampling switch before C1 and R7.
    pub(crate) fn sample_hold_input_volts(&self, low_range: bool) -> f64 {
        let source = if low_range { self.low } else { self.normal };
        source - self.input_bias
    }

    pub fn sample(
        &mut self,
        coefficients: &NoiseCoefficients,
        low_range: bool,
        group: usize,
    ) -> f32 {
        // Three independent unit uniforms centered on zero have variance 1/4.
        let mut innovation = 0.;
        for _ in 0..3 {
            self.random_state = self
                .random_state
                .wrapping_mul(1_664_525)
                .wrapping_add(1_013_904_223 + 2 * group as u32);
            innovation += f64::from(self.random_state as i32) / 2147483648.;
        }
        coefficients.normal.advance(&mut self.normal, innovation);
        coefficients.low.advance(&mut self.low, innovation);
        let signal = if low_range { self.low } else { self.normal };
        self.input_bias += coefficients.input_coupling * (signal - self.input_bias);
        let coupled = signal - self.input_bias;
        self.output_bias += coefficients.output_coupling * (coupled - self.output_bias);
        (coupled - self.output_bias).clamp(-5., 10.) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controller_noise_changes_bandwidth_with_range() {
        for rate in [44100, 48000, 96000] {
            let coefficients = NoiseCoefficients::new(rate as f32);
            let mut normal = ControllerNoise::default();
            let mut low = ControllerNoise::default();
            let mut other = ControllerNoise::default();
            let mut repeat = ControllerNoise::default();
            let mut last = [0.; 2];
            let mut differences = [0.; 2];
            let mut energy = [0.; 2];
            let mut correlation = 0.;
            for _ in 0..rate {
                let white = normal.sample(&coefficients, false, 0);
                assert_eq!(repeat.sample(&coefficients, false, 0), white);
                correlation += f64::from(white * other.sample(&coefficients, false, 1));
                for (index, sample) in [white, low.sample(&coefficients, true, 0)]
                    .into_iter()
                    .enumerate()
                {
                    assert!((-5.0..=10.).contains(&sample));
                    let voltage = f64::from(sample);
                    energy[index] += voltage * voltage;
                    differences[index] += (voltage - last[index]).powi(2);
                    last[index] = voltage;
                }
            }
            let rms = energy.map(|total| (total / f64::from(rate)).sqrt());
            let ratio = differences[1] / differences[0];
            println!("{rate} Hz normal/LOW RMS {rms:.4?} V, difference energy ratio {ratio:.5}");
            assert!((0.78..0.89).contains(&rms[0]));
            assert!((0.65..1.3).contains(&rms[1]));
            assert!(ratio < 0.04);
            assert!((correlation / energy[0]).abs() < 0.03);
        }
    }
}
