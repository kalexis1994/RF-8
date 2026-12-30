//! Solve IC27A and the BA662 return together. Each Newton step reduces
//! the four implicit capacitor equations to a single affine feedback loop.
use super::{
    network::*,
    transconductance::{DifferentialPair, Tangent, tangent},
};

#[derive(Default, Clone, Copy)]
pub(super) struct Cascade {
    memory: [f64; 4],
    return_memory: f64,
}

#[derive(Clone, Copy)]
struct Stage {
    gain: f64,
    offset: f64,
}

impl Stage {
    fn linearize(memory: f64, step: f64, transfer: Tangent) -> Self {
        let inverse = (1. + step * transfer.slope).recip();
        Self {
            gain: step * transfer.slope * inverse,
            offset: (memory + step * transfer.intercept) * inverse,
        }
    }

    fn output(self, input: f64) -> f64 {
        self.gain * input + self.offset
    }
}

struct Loop<'a> {
    pairs: &'a [DifferentialPair; 4],
    direct: f64,
    compensation: f64,
    feedback: f64,
    resonance: f64,
    steps: [f64; 4],
}

impl Loop<'_> {
    fn solve(&self, stages: [Stage; 4], return_path: Tangent) -> [f64; 4] {
        let [first, second, third, fourth] = stages;
        let offset = fourth.output(third.output(second.output(first.offset)));
        let gain = first.gain * second.gain * third.gain * fourth.gain;
        let feedback = self.resonance * return_path.slope * self.feedback;
        let source = self.direct
            + self.resonance * (return_path.intercept + return_path.slope * self.compensation);
        let input = (source - feedback * offset) / (1. + feedback * gain);
        let a = first.output(input);
        let b = second.output(a);
        let c = third.output(b);
        [a, b, c, fourth.output(c)]
    }

    fn refine(&self, memory: [f64; 4], estimate: [f64; 4]) -> [f64; 4] {
        let [first, second, third, fourth] = estimate;
        let error = self.compensation - self.feedback * fourth;
        let return_path = tangent(error, RESONANCE_SCALE);
        let input =
            self.direct + self.resonance * (return_path.slope * error + return_path.intercept);
        let stages = [
            Stage::linearize(
                memory[0],
                self.steps[0],
                self.pairs[0].linearize(input - first),
            ),
            Stage::linearize(
                memory[1],
                self.steps[1],
                self.pairs[1].linearize(first - second),
            ),
            Stage::linearize(
                memory[2],
                self.steps[2],
                self.pairs[2].linearize(second - third),
            ),
            Stage::linearize(
                memory[3],
                self.steps[3],
                self.pairs[3].linearize(third - fourth),
            ),
        ];
        self.solve(stages, return_path)
    }
}

impl Cascade {
    pub(super) fn initialize_bias(&mut self, volts: f64) {
        self.memory = [volts; 4];
        self.return_memory = volts;
    }

    pub fn advance(
        &mut self,
        input: f64,
        feed: f64,
        steps: [f64; 4],
        resonance: f64,
        coupling: Coupling,
        pairs: &[DifferentialPair; 4],
    ) -> [f64; 3] {
        let network = Loop {
            pairs,
            direct: SOURCE_GAIN * input,
            compensation: feed + coupling.direct * self.return_memory,
            feedback: coupling.direct,
            resonance,
            steps,
        };
        let unity = Tangent {
            slope: 1.,
            intercept: 0.,
        };
        let stages =
            std::array::from_fn(|index| Stage::linearize(self.memory[index], steps[index], unity));
        let estimate = network.solve(stages, unity);
        let mut outputs = network.refine(self.memory, estimate);
        // A loud edge at high resonance can leave the small-signal region.
        // Bound solver work even with extreme sample-accurate automation.
        if outputs
            .iter()
            .zip(estimate)
            .any(|(new, old)| (new - old).abs() > 0.01)
        {
            outputs = network.refine(self.memory, outputs);
        }
        for (memory, volts) in self.memory.iter_mut().zip(outputs) {
            *memory = 2. * volts - *memory;
        }
        coupling.highpass(&mut self.return_memory, outputs[3]);
        // Keep the original 12 and 24 dB taps in host order.
        [outputs[1], outputs[3], outputs[2]]
    }
}
