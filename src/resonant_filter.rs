use crate::parameters::*;
#[derive(Default, Clone, Copy)]
pub struct ResonantFilter {
    poles: [f32; 4],
}
impl ResonantFilter {
    pub fn process(
        &mut self,
        input: f32,
        cutoff_hz: f32,
        sample_rate_hz: f32,
        parameters: &Parameters,
    ) -> f32 {
        // Four trapezoidal one-poles with implicit negative feedback.
        // Solve the linear loop before committing integrator states.
        let warped_cutoff = (std::f32::consts::PI * cutoff_hz / sample_rate_hz).tan();
        let integration_gain = warped_cutoff / (1. + warped_cutoff);
        let feedback = 3.88 * parameters[RESONANCE];
        let [s0, s1, s2, s3] = self.poles;
        let memory = (1. - integration_gain)
            * (((s0 * integration_gain + s1) * integration_gain + s2) * integration_gain + s3);
        let mut stage_signal = (input - feedback * memory)
            / (1.
                + feedback
                    * integration_gain
                    * integration_gain
                    * integration_gain
                    * integration_gain);
        let mut second_stage = 0.;
        for (stage_index, state) in self.poles.iter_mut().enumerate() {
            let increment = (stage_signal - *state) * integration_gain;
            stage_signal = *state + increment;
            *state = stage_signal + increment;
            if stage_index == 1 {
                second_stage = stage_signal;
            }
        }
        if parameters[FILTER_SLOPE] < 0.5 {
            second_stage
        } else {
            stage_signal
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slope_switch_selects_a_steeper_stopband() {
        let measure = |slope| {
            let mut filter = ResonantFilter::default();
            let mut parameters = FACTORY_PROGRAMS[0].1;
            parameters[FILTER_SLOPE] = slope;
            parameters[RESONANCE] = 0.;
            let mut energy = 0.;
            for frame in 0..4096 {
                let input = (std::f32::consts::TAU * 4000. * frame as f32 / 48000.).sin();
                let output = filter.process(input, 1000., 48000., &parameters);
                if frame >= 1024 {
                    energy += output * output;
                }
            }
            energy
        };
        let shallow = measure(0.);
        let steep = measure(1.);
        assert!(steep > 0. && shallow / steep > 100.);
    }
}
