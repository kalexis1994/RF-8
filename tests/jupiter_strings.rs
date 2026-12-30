//! Check D2 on the first isolated chord without external media.
mod support;
use support::{RATE_HZ, Spectrum, render_dry_chord};

fn mean_power(samples: &[f32]) -> f64 {
    samples
        .iter()
        .map(|sample| f64::from(*sample).powi(2))
        .sum::<f64>()
        / samples.len() as f64
}

#[test]
fn strings_keep_the_played_octave_and_swell_into_the_chord() {
    let audio = render_dry_chord("modern-02", [55, 58, 62], 2800);
    let sustain = &audio[4 * RATE_HZ / 5..];
    let spectrum = Spectrum::measure(sustain);
    // The 16-foot interpretation puts all three fundamentals below 155 Hz.
    let lower_register = spectrum.share_db(65, 155);
    assert!(lower_register < -25., "Lower register {lower_register} dB");
    for (low, high) in [(187, 208), (225, 244), (283, 305)] {
        let fundamental = spectrum.share_db(low, high);
        assert!(
            fundamental > -12.,
            "Fundamental near {low} Hz at {fundamental} dB"
        );
    }
    let presence = spectrum.share_db(1600, 3200);
    assert!((-25.0..-19.0).contains(&presence), "Presence {presence} dB");

    // Compare unfiltered mono levels regardless of monitor width or gain.
    let relative_db = |samples| 10. * (mean_power(samples) / mean_power(sustain)).log10();
    let attack = relative_db(&audio[..3 * RATE_HZ / 20]);
    let rise = relative_db(&audio[3 * RATE_HZ / 20..7 * RATE_HZ / 20]);
    assert!((-18.0..-12.0).contains(&attack), "Attack {attack} dB");
    assert!((-7.0..-2.0).contains(&rise), "Rise {rise} dB");
}
