use super::tables::DECIMATION_WEIGHTS;

#[derive(Clone, Copy)]
pub struct Decimator {
    history: [f32; 128],
    cursor: usize,
}
impl Default for Decimator {
    fn default() -> Self {
        Self {
            history: [0.; 128],
            cursor: 0,
        }
    }
}
impl Decimator {
    pub fn push(&mut self, signal: f32) {
        self.cursor = (self.cursor + 1) & 127;
        self.history[self.cursor] = signal;
    }
    pub fn output(&self) -> f32 {
        let mut output = self.history[self.cursor.wrapping_sub(32) & 127] * DECIMATION_WEIGHTS[32];
        for (index, weight) in DECIMATION_WEIGHTS[..32].iter().enumerate() {
            let first = self.history[self.cursor.wrapping_sub(index) & 127];
            let last = self.history[self.cursor.wrapping_sub(64 - index) & 127];
            output += weight * (first + last);
        }
        output
    }
}
