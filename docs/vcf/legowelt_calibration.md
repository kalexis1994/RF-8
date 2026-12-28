# VCF calibration with six Legowelt recordings

[Source and screening](../legowelt_screening.md) · [Rust bench](../../examples/calibrate_vcf/main.rs) · [Small-signal response](../../src/filter/linear_response.rs)

RF-8 0.22.1 reproduces the three **SawFiltered** sweeps and the three
**Short PWM less res** spectra more closely at 24 dB/octave than at
12 dB/octave. The two families use separate filter settings. The recordings
lack panel positions, an unfiltered input and a documented signal chain.
These estimates are reproducible bench settings. They leave the global
calibration, presets and voice tolerances unchanged.

## Saw sweep

Use `Synth SawFiltered3.wav` and `Synth SawFiltered2.wav` to fit one
patch. Reserve `Synth SawFiltered1.wav` for a check at the middle register.
The table reports RMS differences in dB. Static predicts zero motion.
The two slope columns in each metric are full processor renders.

| Take | MIDI | Role | Static | Motion 12 | Motion 24 | Spectrum 12 | Spectrum 24 |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 3 | 48 | Fit | 3.578 | 0.912 | 0.519 | 3.424 | 1.186 |
| 1 | 60 | Check | 3.436 | 0.980 | 0.582 | 2.983 | 1.666 |
| 2 | 72 | Fit | 2.693 | 0.612 | 0.305 | 2.277 | 1.362 |

At 44.1 kHz, track the fundamental in 26 Hann windows of 80 ms centered
at 0.1 through 2.6 s. Use a 32768-point FFT and follow 20, 16 and 10
harmonics from low to high register respectively. For the spectrum metric,
subtract each frame's mean harmonic level in dB. For motion, also subtract
each harmonic's time average. This suppresses fixed spectral coloration,
including any fixed high-pass response. The two scores answer different
questions. A close match in motion can still leave a timbre difference.

Fit the small-signal circuit with the HPF open and an exponential contour
in log frequency. The effective single-pole frequency follows

```text
pole(t, k) = base * 2^(tracking * (k - 60)/12 + span * exp(-t * rate(k)/(tau * rate(60))))
```

Here k is MIDI key and rate is the engine's envelope key rate or unity.
Bounded coordinate descent from three starting points weights the two
training notes equally. Turning on ENV-1 key follow reduces training
motion error from 0.791 to 0.743 dB at 12 dB/octave and from 0.545 to
0.434 dB at 24 dB/octave. The preferred estimate gives a 1709 Hz base
at MIDI 60, 1.375 octaves of initial excursion, 0.808 s time constant,
0.703 octaves of tracking per octave and 1.541 feedback gain. The gain
is dimensionless. It does not directly specify Q. The fitted pole moves
from 3969 to 1776 Hz at MIDI 60 over the analysis window. This is a model
estimate of one stage, distinct from the overall −3 dB point.

### Equivalent RF-8 settings

| dB/oct | Cutoff | Resonance | Tracking | ENV depth | ENV-1 decay | Key follow |
| ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 12 | 0.592794 | 0.480829 | 0.703784 | 0.294377 | 0.754096 | On |
| 24 | 0.617653 | 0.471758 | 0.703369 | 0.229211 | 0.740965 | On |

The bench maps feedback through the generated resonance table and inverts
the loaded decay control. [Render settings](../../examples/calibrate_vcf/render.rs)
use a fresh processor per note, 128-sample blocks, scanned controls,
velocity 96, VCO-1 alone, minimum HPF and zero vibrato and filter LFO
depth. ENV-1 drives cutoff with minimum attack and zero sustain. ENV-2
holds full sustain. All other controls start at panel defaults.

## Static pulse cross-check

Use `Synth Short PWM less res 2.wav` to fit a shared filter. Keep it
fixed for takes 1 and 3. Each take supplies its own median duty from the
[edge detector](../../examples/calibrate_pwm/edges.rs). The checks test
transfer across widths conditional on measured duty.

| Take | Role | Duty | Harmonics | Spectrum 12 | Spectrum 24 |
| --- | --- | ---: | ---: | ---: | ---: |
| 1 | Check | 13.44% | 23 | 2.547 | 1.632 |
| 2 | Fit | 29.57% | 23 | 2.594 | 1.245 |
| 3 | Check | 49.02% | 24 | 2.440 | 1.134 |

At 48 kHz, project a Hann window from 0.10 to 0.50 s onto the first
30 harmonics of the measured carrier. Retain recorded partials above
−83 dBFS with `abs(sin(pi * n * duty)) > 0.30` to avoid pulse nulls.
For the fit, subtract the ideal pulse envelope
`20 log10(abs(sin(pi * n * duty)) / n)` in dB. Search 256 cutoff codes
and 101 feedback values from 0 through 3.83. Compare actual manual pulse
renders at MIDI 60 with one level offset per take using the same harmonics.
The reported errors include any residual pulse-width mismatch.

With tracking and contour depth at zero, the 24 dB/octave estimate uses
cutoff 182/255 (0.713725, 3106 Hz per pole). The 12 dB/octave alternative
uses 145/255 (0.568627, 1261 Hz). Both fits reach the lower feedback
bound. This gives weak evidence about the physical resonance setting.

## Remaining uncertainty

With the 24 dB/octave saw profile, RF-8 exceeds the level-matched
recording near 525 Hz by 2.25, 3.47 and 3.16 dB from low to high notes.
In the pulse checks the second harmonic differs by only 0.53 and 0.20 dB
in takes 1 and 2. Take 3 excludes that harmonic near a null. A global
correction around 525 Hz would risk degrading the pulse match. To separate
source spectrum, HPF, resonance and drive, compare the same oscillator
through open and stepped filter settings at known levels on one unit.

## Reproduction

From the repository root with the original mono PCM16 files in the
reference directory, use fresh CSV destinations or omit them for console
summaries. The saw CSV includes the fitted pole and both measured and
rendered harmonic motion. Pulse error is recorded minus rendered after
level matching. Keep recordings and generated tables out of Git.

```sh
cargo test --locked --example calibrate_vcf
cargo run --locked --release --example calibrate_vcf -- local/references/Legowelt_JP8 local/vcf-saw.csv
cargo run --locked --release --example calibrate_vcf -- --pulse local/references/Legowelt_JP8 local/vcf-pulse.csv
```
