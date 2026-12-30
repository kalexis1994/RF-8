//! Optional reflections and a delayed sweep for the stereo difference channel.
//! The delay time is an estimate from the software demo. The reflection
//! pattern and feedback amount are RF-8 monitoring choices.
const REPEAT_MS: f32 = 506.05;
const REFLECTIONS_MS: [[f32; 2]; 8] = [
    [30.7, 35.3],
    [42.9, 54.7],
    [67.1, 71.9],
    [87.3, 94.1],
    [112.9, 125.3],
    [149.3, 163.3],
    [200.5, 214.9],
    [251.7, 268.1],
];

pub(super) struct StereoEcho {
    history: Box<[f32]>,
    cursor: usize,
    valid: usize,
    reflections: [[usize; 2]; 8],
    amount: f32,
}

impl StereoEcho {
    pub(super) fn new(rate: f32) -> Self {
        let samples = |ms: f32| (ms * rate * 0.001).round() as usize;
        Self {
            history: vec![0.; samples(REPEAT_MS)].into_boxed_slice(),
            reflections: REFLECTIONS_MS.map(|pair| pair.map(samples)),
            cursor: 0,
            valid: 0,
            amount: 0.,
        }
    }

    pub(super) fn reset(&mut self) {
        self.cursor = 0;
        self.valid = 0;
        self.amount = 0.;
    }

    fn read(&self, age: usize) -> f32 {
        if age > self.valid {
            return 0.;
        }
        let index = if self.cursor < age {
            self.cursor + self.history.len() - age
        } else {
            self.cursor - age
        };
        self.history[index]
    }

    pub(super) fn blend(
        &mut self,
        mid: f32,
        short_side: f32,
        width: f32,
        target: f32,
        step: f32,
    ) -> f32 {
        if target == 0. && self.amount < 1e-5 {
            if self.valid != 0 {
                self.reset();
            }
            return short_side;
        }
        self.amount += step * (target - self.amount);
        let repeat = self.read(self.history.len());
        let mut return_signal = repeat;
        for (index, &[first, second]) in self.reflections.iter().enumerate() {
            let gain = 0.34 * (1. - 0.1 * index as f32);
            return_signal += gain * (self.read(first) - self.read(second));
        }
        // Only the main repeat recirculates. Flush inaudible tails before
        // they become subnormal, even if the host keeps sending silence.
        let send = mid + 0.30 * repeat;
        self.history[self.cursor] = if send.abs() < 1e-15 { 0. } else { send };
        self.cursor += 1;
        if self.cursor == self.history.len() {
            self.cursor = 0;
        }
        self.valid = (self.valid + 1).min(self.history.len());
        short_side * (1. - 0.64 * self.amount) + width * self.amount * return_signal
    }
}
