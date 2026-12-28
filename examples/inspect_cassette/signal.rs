//! Demodulator for the 5500 Hz mono JP-8 archive transfer.
const RATE: usize = 5500;
const BAUD: usize = 300;

fn samples(wave: &[u8]) -> Option<&[u8]> {
    let header = wave.get(..44)?;
    if &header[..4] != b"RIFF"
        || &header[8..16] != b"WAVEfmt "
        || header[16..24] != [16, 0, 0, 0, 1, 0, 1, 0]
        || header[24..28] != (RATE as u32).to_le_bytes()
        || header[32..36] != [1, 0, 8, 0]
        || &header[36..40] != b"data"
    {
        return None;
    }
    let size = u32::from_le_bytes(header[40..44].try_into().ok()?) as usize;
    wave[44..].get(..size)
}

fn tone_runs(data: &[u8]) -> Option<Vec<bool>> {
    // x[n-1] + x[n+1] = 2 cos(omega) x[n]. Compare the fitted
    // coefficient against -0.7, between the two carriers.
    let scores: Vec<_> = data
        .windows(3)
        .map(|window| {
            let centered = |i: usize| i32::from(window[i]) - 128;
            centered(1) * (10 * (centered(0) + centered(2)) + 7 * centered(1))
        })
        .collect();
    let mut high = true;
    let mut start = None;
    let mut bits = Vec::new();
    for (index, window) in scores.windows(8).enumerate() {
        let mark = window.iter().sum::<i32>() <= 0;
        if mark == high {
            continue;
        }
        if let Some(begin) = start {
            let duration: usize = index - begin;
            let count = (duration * BAUD + RATE / 2) / RATE;
            if count == 0 || (duration * BAUD).abs_diff(count * RATE) > RATE / 3 {
                return None;
            }
            bits.extend(std::iter::repeat_n(high, count));
        }
        high = mark;
        start = Some(index);
    }
    // The closing pilot supplies the remaining stop bits.
    if !high || bits.is_empty() || scores.len() - start? < RATE / BAUD * 2 {
        return None;
    }
    bits.extend([true; 10]);
    Some(bits)
}

pub fn decode(wave: &[u8]) -> Option<Vec<u8>> {
    let bits = tone_runs(samples(wave)?)?;
    let mut remaining = bits.as_slice();
    let mut bytes = Vec::new();
    while let Some(start) = remaining.iter().position(|&bit| !bit) {
        let frame = remaining.get(start..start + 11)?;
        if !frame[9] || !frame[10] {
            return None;
        }
        let byte = frame[1..9]
            .iter()
            .enumerate()
            .fold(0, |value, (shift, &bit)| value | (u8::from(bit) << shift));
        bytes.push(byte);
        remaining = &remaining[start + 11..];
    }
    Some(bytes)
}
