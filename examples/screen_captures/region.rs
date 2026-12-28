//! Select a contiguous plateau by waveform similarity and frequency range.
use super::periodicity::Frame;

pub fn usable(frame: &Frame, threshold: f64) -> bool {
    frame.level >= threshold && frame.similarity >= 0.86 && frame.hz > 0.
}

pub fn cents(ratio: f64) -> f64 {
    1200. * ratio.log2()
}

#[derive(Default, Debug)]
pub struct Region {
    pub start: usize,
    pub count: usize,
    pub median_hz: f64,
    pub span_cents: f64,
}

pub fn select(frames: &[Frame], threshold: f64) -> Region {
    let mut result = Region::default();
    for (start, frame) in frames.iter().enumerate() {
        if !usable(frame, threshold) {
            continue;
        }
        let (mut low, mut high) = (frame.hz, frame.hz);
        for (offset, current) in frames[start..].iter().enumerate() {
            if !usable(current, threshold) {
                break;
            }
            low = low.min(current.hz);
            high = high.max(current.hz);
            let span = cents(high / low);
            if span > 30. {
                break;
            }
            if offset + 1 > result.count {
                result = Region {
                    start,
                    count: offset + 1,
                    span_cents: span,
                    median_hz: 0.,
                };
            }
        }
    }
    if result.count >= 3 {
        let mut pitches: Vec<_> = frames[result.start..result.start + result.count]
            .iter()
            .map(|v| v.hz)
            .collect();
        pitches.sort_by(f64::total_cmp);
        result.median_hz = (pitches[(pitches.len() - 1) / 2] + pitches[pitches.len() / 2]) * 0.5;
        result
    } else {
        Region::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_bridge_a_pitch_change_or_a_gap() {
        let mut frames = [Frame {
            hz: 120.,
            level: 0.4,
            similarity: 0.98,
        }; 12];
        frames[4].level = 0.;
        frames[9].hz = 130.;
        frames[11].similarity = 0.3;
        assert_eq!(select(&frames, 0.01).count, 4);
        assert_eq!(select(&frames[9..], 0.01).count, 0);
    }
}
