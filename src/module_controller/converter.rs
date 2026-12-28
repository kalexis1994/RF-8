//! Optional measured transfer errors relative to the ideal converter.
#[derive(Clone, Copy, Default)]
pub(super) struct Converter {
    corrections: [f64; 14],
    offset_volts: f64,
    bits: usize,
}

impl Converter {
    /// Fit independent binary weights from one-hot codes, least significant first.
    pub fn measured(zero_volts: f64, one_hot_volts: &[f64]) -> Option<Self> {
        let bits = one_hot_volts.len();
        if !matches!(bits, 8 | 12 | 14) || !(-0.1..=0.1).contains(&zero_volts) {
            return None;
        }
        let step = (if bits == 8 { 5. } else { 10. }) / (1 << bits) as f64;
        let mut result = Self {
            bits,
            offset_volts: zero_volts,
            ..Default::default()
        };
        for (bit, &volts) in one_hot_volts.iter().enumerate() {
            let ideal = step * (1 << bit) as f64;
            let error = volts - zero_volts - ideal;
            if !error.is_finite() || error.abs() > 0.05 * ideal + step || volts <= zero_volts {
                return None;
            }
            result.corrections[bit] = error;
        }
        Some(result)
    }

    pub fn apply(&self, volts: f64, bits: usize) -> f64 {
        if self.bits != bits {
            return volts;
        }
        let limit = if bits == 8 { 5. } else { 10. };
        if !(0.0..limit).contains(&volts) {
            return volts;
        }
        let mut code = (volts * ((1 << bits) as f64 / limit)).round() as u16;
        let mut output = volts + self.offset_volts;
        while code != 0 {
            output += self.corrections[code.trailing_zeros() as usize];
            code &= code - 1;
        }
        output.clamp(0., limit)
    }
}
