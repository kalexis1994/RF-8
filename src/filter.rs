//! One complete JP-8 audio filter path per physical voice, TP4 to VCA input.
mod calibration;
pub use calibration::FilterCalibration;
mod cascade;
mod controls;
mod network;
mod transconductance;
mod variation;
pub(crate) use controls::{FilterCoefficients, FilterFrame, Panel};
pub(crate) use network::TP4_PEAK_VOLTS;
use network::*;

/// Voltage at the selected coupling network, before R160A/R161A attenuation.
pub(crate) const OUTPUT_VOLTS_PER_UNIT: f64 = TP4_PEAK_VOLTS * SOURCE_GAIN;

// VR14 production trim. The service tuning procedure uses a higher gain.
const MAXIMUM_RESONANCE: f64 = 3.83;

#[derive(Default, Clone, Copy)]
pub(crate) struct VoiceFilter {
    pub calibration: FilterCalibration,
    highpass_memory: f64,
    feed_memory: f64,
    cascade: cascade::Cascade,
    output_memory: [f64; 3],
}

impl VoiceFilter {
    fn feedback(&self, frame: FilterFrame) -> f64 {
        frame.resonance
            * self
                .calibration
                .feedback_gain
                .unwrap_or(frame.resonance_limit)
    }

    // Before the first gate, the free-running VCOs have already charged the
    // module capacitors. At DC an active HPF absorbs TP4 bias. At bypass the
    // bias reaches IC27 and charges all three tap capacitors equally.
    pub fn initialize_bias(&mut self, tp4_volts: f64, frame: FilterFrame) {
        let input = if frame.highpass_hz > 0. {
            self.highpass_memory = tp4_volts + self.calibration.highpass_offset_volts;
            -self.calibration.highpass_offset_volts
        } else {
            tp4_volts
        };
        self.feed_memory = input;
        let offset = self.calibration.resonance_offset_volts;
        let bias = SOURCE_GAIN * input
            + self.feedback(frame)
                * RESONANCE_SCALE
                * crate::bipolar::pair_current(offset / RESONANCE_SCALE);
        self.cascade.initialize_bias(bias);
        self.output_memory = [bias; 3];
    }

    pub fn process(
        &mut self,
        input: [f64; crate::oscillator::SUBSTEPS],
        circuit: Circuit,
        frame: FilterFrame,
        cutoff_hz: f64,
    ) -> [f64; crate::oscillator::SUBSTEPS] {
        // Resolve rapid returns of the feedback loop at high cutoff.
        let subdivide = circuit.seconds * cutoff_hz > 0.04;
        let circuit = if subdivide {
            Circuit::new(circuit.seconds * 0.5)
        } else {
            circuit
        };
        let mut steps = self.calibration.steps(circuit, cutoff_hz);
        let mut pairs = self.calibration.pairs;
        if frame.spread != 0. {
            variation::VOICES[frame.voice].apply(frame.spread, &mut steps, &mut pairs);
        }
        let highpass_step = if self.calibration.control_curves.is_some() {
            circuit.prewarp(frame.highpass_hz)
        } else {
            circuit.prewarp(frame.highpass_hz) * self.calibration.highpass_rate
        };
        let resonance = self.feedback(frame);
        let mut step = |sample| {
            let volts = transconductance::highpass(
                &mut self.highpass_memory,
                sample * TP4_PEAK_VOLTS,
                highpass_step,
                self.calibration.highpass_offset_volts,
            );
            let feed = FEED_GAIN * circuit.feed.highpass(&mut self.feed_memory, volts)
                + self.calibration.resonance_offset_volts;
            let taps =
                self.cascade
                    .advance(volts, feed, steps, resonance, circuit.feedback, &pairs);
            // Track all coupling capacitors through live slope changes.
            let mut outputs = taps;
            for (volts, memory) in outputs.iter_mut().zip(&mut self.output_memory) {
                *volts = circuit.output.highpass(memory, *volts);
            }
            outputs[frame.tap_index] / OUTPUT_VOLTS_PER_UNIT
        };
        input.map(|sample| {
            let first = step(sample);
            if subdivide {
                0.5 * (first + step(sample))
            } else {
                first
            }
        })
    }
}

#[cfg(test)]
mod control_tests;
#[cfg(test)]
mod distortion_tests;
#[cfg(test)]
mod nonlinear_reference;
#[cfg(test)]
mod profile_tests;
#[cfg(test)]
mod response_tests;
#[cfg(test)]
mod service_tests;
#[cfg(test)]
mod spectrum_tests;
