# Legowelt JP-8 capture screening

[Source and current download](https://legowelt.org/samples/) · [Pack description](https://legowelt.org/jupiter-8-sample-pack/) · [Rust screening tool](../examples/screen_captures/main.rs) · [Program measurements](program_comparison.md)

## Scope

The artist's January 2024 transfer lists 500 WAV files. Its readme
identifies a Roland Jupiter-8. The files have descriptive names, with
no verified assignments to factory programs or documented control
settings. The transfer also includes artwork and a readme.

| Group | Listed | Measured |
| --- | ---: | ---: |
| Arp | 15 | 0 |
| Bass | 55 | 53 |
| FX | 91 | 86 |
| Pad | 41 | 41 |
| Synth | 298 | 290 |

Thirty loops, sequences and possible performances were screened by
name only. The 470 measured mono 16-bit recordings total 2,877.9 s,
with 369 at 44.1 kHz and 101 at 48 kHz. All had distinct PCM payloads.
351 contained at least one qualifying run and 166 had a run of at
least two seconds. The final screen selected 40. Another 35 reached
within 0.01% of digital full scale. This flag alone cannot prove
clipping. Avoid using those files to fit absolute levels or distortion.

## Where to start

Names preserve the spelling of the original files. Times are local to
each WAV. Period frequency refers to the composite signal. An octave
mixture or a chord can also form a periodic waveform.

| File or series | Observation | Appropriate comparison |
| --- | --- | --- |
| Synth PureFilterdTone1 | 8.70 s at 261.16 Hz, 0.98 cent span. H2 and H3 are −40.17 and −11.69 dB relative to H1 | Odd harmonic balance after filtering. The onset is already loud |
| Synth Simpliotone | 7.85 s at 129.22 Hz, 2.18 cent span. H2 −33.98 dB, H3 −12.97 dB | Odd harmonics in a second register |
| Synth SawFiltered3, 1, 2 | 131.05, 262.45 and 526.03 Hz with 5.30, 4.20 and 4.25 s regions | Compare spectrum by register. Different settings or beating could account for the differences |
| Synth Cat Like 1, 2 Buzzy, 3 Short Attack, 5 Thick | Periods near 65.5 Hz with RMS rises of 460, 305, 5 and 25 ms | Whole-sound attacks at similar pitch. The short attack may be trimmed |
| Synth ExtremeJupiPWM and ExtremeJupiPWM2 | Both have an H2 power fraction cycle near 0.94 Hz. The second exceeds the pitch span limit | Check slow harmonic motion. The source could include beating |
| Synth PWM long 1–3 | About 130.8 pulse cycles per second | [Separate vibrato from width recovery and slow PWM](lfo/pwm_calibration.md) |
| FX NoisePercussion1–3 | Aperiodic, approximately half a second each | Noise burst color only. No stationary raw noise reference |
| Synth SimplePulse1–3 | 241, 307 and 15 near-rail samples | Exclude from nonlinearity fits |
| Synth Sawnorm1–3 | Multiple strong non-octave components | Avoid treating these as isolated sawtooth outputs |

For the PWM pair, project Hann windows of max(80 ms, three periods)
onto harmonics 1–4 at 32.12 Hz every 10 ms. Keep the interval between
the first and last windows above 5% of maximum summed harmonic power.
Subtract the mean H2 fraction, taper and find the strongest spectral
component above 0.4 Hz. The 5th–95th percentile fractions are 0.078–0.568
and 0.072–0.543 respectively. The limited duration constrains resolution.

Follow-up spectra of ExtremeJupiPWM and ExtremeJupiPWM2 show two
harmonic series. Peaks near 64.11 and 65.05 Hz separate by 0.94 Hz,
those near 128.22 and 130.11 Hz by 1.89 Hz and those near 256.44
and 260.21 Hz by 3.77 Hz. Increasing separation is consistent with
beating. Exclude this pair from LFO rate calibration.

## Filter calibration

The [VCF comparison](vcf/legowelt_calibration.md) tests the two slopes
on three SawFiltered sweeps and three static pulses. It includes the
RF-8 settings, checks on reserved takes and reproduction commands.

## Checks against RF-8 0.21.0

These are comparisons to different patches in similar registers. The
gate start, recording chain, edits, voice assignment and effect settings
are unknown. Measurements start at the file boundary. The chosen RF-8
gate length is an analysis window. No hardware release timing is inferred.

- **35 Lo Brass**, MIDI 48, 4 s. Both Synth Splashy Bright Brass one note
  files have periods near 65.6 Hz. In the 100–150 ms window, energy above
  2 kHz relative to the 40 Hz–12 kHz band was −21.01 dB on RF-8 and
  −10.85 / −10.40 dB on the captures. By 2 s the relationship reverses.
  Compare the changing spectral contour before considering any fixed EQ.
- **31 Lo Strings**, MIDI 72, 8 s. Synth SluwieSaw2 has an 8.55 s
  region near 260.92 Hz. The RMS rise in this comparison was about
  5.33 s against 0.54 s on RF-8. Use it to test slow swells. At MIDI 36
  the second check with Synth Huge Dark String Thing yielded 5.66 s
  against 0.89 s. Neither identifies a factory timing target.
- **11 Neg Sync**, MIDI 60, 1 s. A search for a falling and recovering
  spectral centroid found Bass Transisto1 near 129.28 Hz. The first
  sweep minimum was around 250–300 ms versus 300–350 ms on RF-8.
  Its recovery is much weaker. This comparison tests detection of motion.
  Neither the file name nor the spectrum establishes oscillator sync.

Keep factory settings and physical calibration unchanged. Identified
captures with documented settings are needed to fit individual circuits.

## Reproduction

Run the tool on a directory of individual unprocessed WAV files. It
accepts mono clips from 0.2 to 60 s at 32–96 kHz. It does not recurse.
Use [the comparison example](program_comparison.md) for paired traces.

```sh
cargo test --locked --example screen_captures
cargo run --locked --release --example screen_captures -- local/references/Legowelt_JP8 > local/screen.csv
cargo run --locked --release --example compare_program -- 35 48 4000 target/brass "local/references/Legowelt_JP8/Synth Splashy Bright Brass one note 1.wav"
```

Use the full selection to repeat the survey. The initial retained subset had
40 shortlisted clips and 16 secondary checks. The PWM follow-up adds
further references outside that selection. Recordings, inventory,
hashes and paired traces stay outside Git.

The screen measures mean-removed 150 ms frames at 50 ms intervals.
It finds autocorrelation peaks between approximately 27 and 1,800 Hz,
favoring the earliest peak within 94% of the best. Frames within 30 dB
of peak short-window RMS with similarity at least 0.86 qualify. The
longest run spanning at most 30 cents must contain at least three frames.
A Hann analysis of up to one second at the center estimates spectral
statistics from 25 Hz to 12 kHz. H2 and H3 ratios become unreliable if
the fundamental is weak or absent.

Candidate selection requires at least two seconds, 90% periodic active
frames, mean similarity of at least 0.97, span at most 15 cents, at least
95% harmonic power, fundamental power at least −12 dB relative to total
in-band power, and zero near-rail samples. These thresholds serve this
survey only. A passing result does not establish a clean oscillator,
a dry signal or a known factory program.
