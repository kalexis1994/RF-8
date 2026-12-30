//! D3 attack and filter decay before stereo monitoring or level matching.
mod support;
use support::{RATE_HZ, Spectrum, render_dry_chord};

#[test]
fn brass_sweep_opens_then_softens_while_the_chord_stays_audible() {
    let chord = render_dry_chord("modern-03", [60, 63, 67], 1400);
    let window =
        |start_ms: usize, end_ms: usize| &chord[start_ms * RATE_HZ / 1000..end_ms * RATE_HZ / 1000];

    // A single peak measurement missed the early filter closure in 0.40.
    for (start, end, expected_db) in [
        (0, 60, -42.0..-28.0),
        (140, 240, -16.0..-8.0),
        (240, 360, -17.0..-8.0),
        (360, 520, -24.0..-15.0),
        (520, 740, -36.0..-26.0),
        (900, 1350, -52.0..-42.0),
    ] {
        let presence = Spectrum::measure(window(start, end)).share_db(1800, 8000);
        assert!(
            expected_db.contains(&presence),
            "Upper partials at {start}–{end} ms contributed {presence} dB"
        );
    }

    let mean_power = |samples: &[f32]| {
        samples
            .iter()
            .map(|sample| f64::from(*sample).powi(2))
            .sum::<f64>()
            / samples.len() as f64
    };
    let attack_db = 10. * (mean_power(window(30, 140)) / mean_power(window(900, 1350))).log10();
    assert!(
        (2.0..9.0).contains(&attack_db),
        "Attack relative to sustain {attack_db} dB"
    );
}
