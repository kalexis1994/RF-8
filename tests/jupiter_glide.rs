//! Check D1 upstream of the stereo monitor without a recorded fixture.
mod support;
use support::{RATE_HZ, Spectrum, render_dry_chord};

#[test]
fn dry_chord_preserves_attack_and_sustained_spectral_balance() {
    let samples = render_dry_chord("modern-01", [46, 70, 74, 79], 1400);
    // Hann windows match the listening comparison. Test the raw mono
    // signal, so stereo width and level matching cannot mask a regression.
    let attack = Spectrum::measure(&samples[..RATE_HZ / 10]);
    let sustain = Spectrum::measure(&samples[3 * RATE_HZ / 5..]);
    let presence = attack.share_db(2000, 6000);
    let treble = attack.share_db(6000, 18000);
    // Measure concentration in the strongest 1% of bins in the presence band.
    // The sweep must stay audible between stationary pulse harmonics.
    let mut upper_partials = sustain.band(1600, 3200).to_vec();
    upper_partials.sort_unstable_by(|a, b| b.total_cmp(a));
    let count = upper_partials.len().div_ceil(100);
    let concentration =
        upper_partials[..count].iter().sum::<f64>() / upper_partials.iter().sum::<f64>();
    assert!(concentration < 0.30, "Concentration {concentration}");
    let bass = sustain.share_db(35, 80);
    assert!(
        (-11.0..-8.0).contains(&presence),
        "Attack presence {presence} dB"
    );
    assert!(
        (-15.0..-10.0).contains(&treble),
        "Attack treble {treble} dB"
    );
    assert!((-17.0..-13.0).contains(&bass), "Held bass {bass} dB");
    // A broad band can hide a resonance peak paired with a loss of upper treble.
    let contrast = sustain.share_db(4800, 6500) - sustain.share_db(10_000, 17_000);
    assert!(
        (4.0..9.0).contains(&contrast),
        "Held treble contrast {contrast} dB"
    );
}
