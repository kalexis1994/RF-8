//! A/D/R panel-to-time calibration, shared by the eight copies of each circuit.
#[derive(Clone, Copy, Default)]
pub struct EnvelopeTiming {
    seconds: Option<[[f64; 5]; 3]>,
}

impl EnvelopeTiming {
    /// Supply rising time curves at 0, 25, 50, 75 and 100% panel travel.
    /// Attack ends at the peak, tails end at 1% residual. Disable key follow.
    pub fn from_seconds(attack: [f64; 5], decay: [f64; 5], release: [f64; 5]) -> Option<Self> {
        let curves = [attack, decay, release];
        for curve in curves {
            if !curve.iter().all(|value| (0.0001..=60.).contains(value))
                || curve.windows(2).any(|pair| pair[0] > pair[1])
            {
                return None;
            }
        }
        Some(Self {
            seconds: Some(curves),
        })
    }

    pub(super) fn durations(&self, positions: [f32; 3]) -> [f64; 3] {
        std::array::from_fn(|stage| {
            let position = f64::from(positions[stage]);
            let tap = loaded_wiper(position);
            let Some(curves) = &self.seconds else {
                let maximum_ms: f64 = if stage == 0 { 5000. } else { 10000. };
                return 0.001 * maximum_ms.powf(tap);
            };
            let left = ((position * 4.) as usize).min(3);
            let start = loaded_wiper(left as f64 / 4.);
            let end = loaded_wiper((left + 1) as f64 / 4.);
            let fraction = (tap - start) / (end - start);
            let lower = curves[stage][left];
            lower * (curves[stage][left + 1] / lower).powf(fraction)
        })
    }
}

// 10 kΩ B track, 4.7 kΩ across the high segment on A, D and R only.
pub(crate) fn loaded_wiper(position: f64) -> f64 {
    let upper = 1. - position;
    position / (position + upper * 0.47 / (upper + 0.47))
}
