//! Reproducible unit-variance excitation. Every circuit owns its own state.
#[derive(Default)]
pub(crate) struct WhiteNoise {
    state: u64,
}

impl WhiteNoise {
    pub fn next(&mut self, increment: u64) -> f64 {
        self.state = self.state.wrapping_add(increment);
        let mut bits = self.state;
        bits = (bits ^ (bits >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        bits = (bits ^ (bits >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        bits ^= bits >> 31;
        // Four centered uniforms, normalized to unit variance.
        let pairs = (bits & 0x0000_ffff_0000_ffff) + ((bits >> 16) & 0x0000_ffff_0000_ffff);
        let sum = (pairs as u32) + ((pairs >> 32) as u32);
        (f64::from(sum) - 131070.) * (1.7320508075688772 / 65536.)
    }
}
