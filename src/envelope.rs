#[derive(Default, Clone, Copy)]
pub struct Envelope {
    value: f32,
    peaked: bool,
}

impl Envelope {
    pub fn advance(&mut self, gate: bool, rates: &[f32; 4]) -> f32 {
        let [attack, decay, sustain, release] = *rates;
        if !gate {
            self.value *= release;
        } else if self.peaked {
            self.value += (sustain - self.value) * decay;
        } else {
            // Curved rise with an asymptote above the peak. The 1.25
            // headroom is provisional until an IR3R01 trace is available.
            self.value += (1.25 - self.value) * attack;
            if self.value >= 1. {
                self.value = 1.;
                self.peaked = true;
            }
        }
        self.value
    }
}
