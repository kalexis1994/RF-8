//! One continuously running module controller per group of four voices.
mod calibration;
#[cfg(test)]
mod calibration_tests;
mod circuit;
mod diodes;
#[cfg(test)]
mod processor_tests;
mod regulator;
#[cfg(test)]
mod tests;

use crate::oscillator::SUBSTEPS;
pub use calibration::NoiseCalibration;
use circuit::{Circuit, Components, Nodes};

const TICK_HZ: f64 = 192000.;
const TICK_SECONDS: f64 = 1. / TICK_HZ;
// At the lowest host rate a frame can span 24 ticks plus one partial tick.
const MAX_INTERVALS: usize = 25;

pub struct NoiseCoefficients {
    parts: Components,
    substep_hz: f64,
}

impl NoiseCoefficients {
    pub fn with_mixer_load(mut self, selected: bool) -> Self {
        if selected {
            self.parts.connect_noise_bus(crate::mixer::NOISE_BUS_OHMS);
        }
        self
    }

    pub fn new(sample_rate_hz: f32) -> Self {
        Self {
            parts: Components::default(),
            substep_hz: f64::from(sample_rate_hz) * SUBSTEPS as f64,
        }
    }
}

pub(crate) struct CaptureSignal {
    volts: [f64; MAX_INTERVALS],
    first_end: f64,
    count: usize,
}

impl CaptureSignal {
    #[cfg(test)]
    pub fn constant(volts: f64) -> Self {
        Self {
            volts: [volts; MAX_INTERVALS],
            first_end: f64::INFINITY,
            count: 1,
        }
    }

    /// Intersect the aperture with the original board intervals, even at 8 kHz.
    pub fn track(&self, start: f64, duration: f64, mut integrate: impl FnMut(f64, f64)) {
        let mut left: f64 = 0.;
        for (index, volts) in self.volts[..self.count].iter().enumerate() {
            let right = self.first_end + index as f64 * TICK_SECONDS;
            let overlap = right.min(start + duration) - left.max(start);
            if overlap > 0. {
                integrate(*volts, overlap);
            }
            left = right;
        }
    }
}

pub(crate) struct NoiseFrame {
    pub audio_volts: [f32; SUBSTEPS],
    pub sample_hold: CaptureSignal,
}

#[derive(Default)]
pub struct ControllerNoise {
    pub calibration: NoiseCalibration,
    random_state: u64,
    circuit: Circuit,
    nodes: Nodes,
    remaining: f64,
}

impl ControllerNoise {
    pub fn reset_signal(&self) -> Self {
        Self {
            calibration: self.calibration,
            ..Self::default()
        }
    }

    fn excitation(&mut self, group: usize) -> f64 {
        // Distinct Weyl increments followed by the SplitMix64 finalizer.
        let increment = [0x9e37_79b9_7f4a_7c15, 0xd1b5_4a32_d192_ed03][group];
        self.random_state = self.random_state.wrapping_add(increment);
        let mut bits = self.random_state;
        bits = (bits ^ (bits >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        bits = (bits ^ (bits >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        bits ^= bits >> 31;
        // Four centered uniforms, normalized to unit variance.
        let pairs = (bits & 0x0000_ffff_0000_ffff) + ((bits >> 16) & 0x0000_ffff_0000_ffff);
        let sum = (pairs as u32) + ((pairs >> 32) as u32);
        (f64::from(sum) - 131070.) * (1.7320508075688772 / 65536.)
    }

    pub fn sample(
        &mut self,
        rates: &NoiseCoefficients,
        early: bool,
        low: bool,
        group: usize,
    ) -> NoiseFrame {
        let mut sample_hold = CaptureSignal {
            volts: [0.; MAX_INTERVALS],
            first_end: 0.,
            count: 0,
        };
        // Express time in units of 1 / (substep_hz * TICK_HZ). This keeps
        // tick boundaries exact for integer host rates without a drifting clock.
        if self.remaining > 0. {
            sample_hold.first_end = self.remaining / rates.substep_hz * TICK_SECONDS;
            sample_hold.volts[0] = self.nodes.sample_hold;
            sample_hold.count = 1;
        } else {
            sample_hold.first_end = TICK_SECONDS;
        }
        let audio_volts = std::array::from_fn(|_| {
            let mut left = TICK_HZ;
            let mut area = 0.;
            while left > 0. {
                if self.remaining == 0. {
                    let excitation = self.excitation(group);
                    self.nodes =
                        self.circuit
                            .tick(&rates.parts, self.calibration, excitation, early, low);
                    self.remaining = rates.substep_hz;
                    sample_hold.volts[sample_hold.count] = self.nodes.sample_hold;
                    sample_hold.count += 1;
                }
                let overlap = self.remaining.min(left);
                area += overlap * self.nodes.audio;
                self.remaining -= overlap;
                left -= overlap;
            }
            (area * TICK_SECONDS) as f32
        });
        NoiseFrame {
            audio_volts,
            sample_hold,
        }
    }
}
