use crate::parameters::*;
// Quadratic edge correction at both sides of a phase wrap.
fn edge_correction(phase: f32, phase_step: f32) -> f32 {
    if phase < phase_step {
        let distance = phase / phase_step - 1.;
        -distance * distance
    } else if phase > 1. - phase_step {
        let distance = (phase - 1.) / phase_step + 1.;
        distance * distance
    } else {
        0.
    }
}

fn waveform(mode: u8, phase: f32, phase_step: f32, pulse_width: f32, noise: f32) -> f32 {
    match mode {
        0 => 1. - 4. * (phase - 0.5).abs(),
        1 => 2. * phase - 1. - edge_correction(phase, phase_step),
        2 => {
            let falling_phase = if phase < pulse_width {
                phase - pulse_width + 1.
            } else {
                phase - pulse_width
            };
            (if phase < pulse_width { 1. } else { -1. }) + edge_correction(phase, phase_step)
                - edge_correction(falling_phase, phase_step)
        }
        _ => noise,
    }
}

#[derive(Default, Clone, Copy)]
pub struct OscillatorPair {
    phase: [f32; 2],
    noise_state: u32,
}
impl OscillatorPair {
    pub fn for_key(key: u8) -> Self {
        Self {
            phase: [0., 0.23],
            noise_state: 0x815d13 ^ key as u32,
        }
    }
    pub fn mix(
        &mut self,
        parameters: &Parameters,
        frequency_ratios: [f32; 2],
        base_phase_step: f32,
        lfo: f32,
    ) -> f32 {
        let width = (parameters[PULSE_WIDTH] + lfo * parameters[PULSE_WIDTH_MODULATION] * 0.4)
            .clamp(0.04, 0.96);
        let step_two = (base_phase_step * frequency_ratios[1]).min(0.44);
        let [phase_one, phase_two] = self.phase;
        self.noise_state ^= self.noise_state << 13;
        self.noise_state ^= self.noise_state >> 17;
        self.noise_state ^= self.noise_state << 5;
        let second_signal = if parameters[OSCILLATOR_TWO_WAVEFORM] == 0. {
            (phase_two * std::f32::consts::TAU).sin()
        } else {
            waveform(
                parameters[OSCILLATOR_TWO_WAVEFORM] as u8,
                phase_two,
                step_two,
                width,
                self.noise_state as i32 as f32 / 2147483648.,
            )
        };
        let step_one = (base_phase_step
            * frequency_ratios[0]
            * (1. + parameters[CROSS_MODULATION] * second_signal * 0.98))
            .clamp(1e-7, 0.44);
        let first_signal = if parameters[OSCILLATOR_ONE_WAVEFORM] == 3. {
            waveform(2, phase_one, step_one, 0.5, 0.)
        } else {
            waveform(
                parameters[OSCILLATOR_ONE_WAVEFORM] as u8,
                phase_one,
                step_one,
                width,
                0.,
            )
        };
        self.phase = [
            (phase_one + step_one).fract(),
            (phase_two + step_two).fract(),
        ];
        if parameters[OSCILLATOR_SYNC] > 0.5 && phase_one + step_one >= 1. {
            self.phase[1] = (phase_one + step_one - 1.) / step_one * step_two;
        }
        first_signal + (second_signal - first_signal) * parameters[OSCILLATOR_MIX]
    }
}
