# Pulse width and vibrato at the RF-8 output

[Legowelt JP-8 screening](../legowelt_screening.md) · [Calibration example](../../examples/calibrate_pwm/main.rs) · [LFO circuit](circuit_model.md) · [ENV timing](../envelopes/results.md)

The [0.22.0 follow-up](../controller/modulation_depth.md) revises the scanned paths and extends the example. This page records the 0.21.0 baseline at commit `e6be15b`.

## What the recordings constrain

The Jupiter-8 owner's manual, printed page 17, describes separate pitch
modulation and pulse width controls. The LFO can sweep from a square wave
toward a narrow pulse and back. ENV-1 can produce a single excursion.
The three Synth PWM long files from [Legowelt](https://legowelt.org/samples/)
support testing these motions independently. Their panel settings, signal
chain, edits, gate times and instrument revision are unknown.

The example runs two diagnostic patches through RF-8 0.21.0. It leaves
the shipped presets, oscillator, controller and physical trims unchanged.
Both patches use MIDI 48, velocity 96, VCO-1 pulse only, open LPF, minimum
HPF, zero resonance, sustained ENV-2 and sine LFO. Each render starts
from reset. The final pass uses the scanned controller of the factory bank.

## Width recovery with pitch modulation

Use Long 1 for fitting. Reserve Long 2 for the final comparison. Both
have a slow, mostly monotonic widening over about 40 vibrato cycles.
The pitch depth is the peak amplitude of the fitted fundamental in cents.

| Signal | Width time constant (s) | Vibrato (Hz) | Depth (cents) | Pitch residual RMS (cents) |
| --- | ---: | ---: | ---: | ---: |
| Long 1 | 2.621 | 6.0222 | 14.478 | 0.666 |
| Long 2 | 2.630 | 6.0214 | 14.522 | 0.809 |
| RF-8 nominal timing | 2.169 | 6.0222 | 15.581 | 0.265 |
| RF-8 adjusted | 2.603 | 6.0222 | 14.478 | 0.245 |
| RF-8 adjusted, scanned | 2.603 | 6.0585 | 16.007 | 0.272 |

- Long 1 gives duty 0.50561 − 0.41747 exp(−t / 2.6214 s). The
  asymptote is extrapolated. Its value above 50% can include timing
  and edge bias. For the ENV-1 route set width to 0.50561 and modulation
  to 0.83493. Use minimum attack, maximum decay and zero sustain.
- Switching ENV-1 to the existing service reference multiplies durations
  by 1.2. This tests the prediction of a 12 s decay to 1% residual.
  Only part of that tail is observed. This fit cannot identify C59,
  the actual decay slider setting or the exact gate onset.
- Enter 6.02219 Hz and initially 0.14478 semitones. Divide the latter
  by the measured RF-8 output/input amplitude ratio to get 0.13453
  semitones. No phase matching or correction from Long 2 is used.

Against individual duty observations in Long 2, the fitted RF-8 recovery
curve has RMS error **2.273 → 0.287 percentage points** with continuous
controls and **0.285** with scanning. Long 2's own exponential fit has a
0.274 point residual. This measures width tracking, not audio similarity.

With scanning, the pitch error increases from −0.044 to +1.485 cents in
depth. The [panel conversion](../../src/module_controller/panel.rs) rounds
the rate to code 183 (6.05848 Hz) and pitch to three steps above code 13
(3 × 12 / 242 semitones). The next lower depth is only two steps.
This exposes the sensitivity to the assumed low-end slider law. A known
pitch setting or measured converter voltage is needed before revising it.

## Slow LFO pulse width modulation

Long 3 covers about 0.98 cycles in the fit window. Fit a sinusoid with
free phase to each trace. Rate estimates depend on shape over such a
short interval. The comparison uses the same take for fit and evaluation.

| Signal | Estimated Hz | Center (%) | Half swing (percentage points) | RMS residual (points) |
| --- | ---: | ---: | ---: | ---: |
| Long 3 | 0.14650 | 29.794 | 19.257 | 0.129 |
| RF-8 centered | 0.14606 | 50.000 | 20.616 | 0.192 |
| RF-8 adjusted | 0.14606 | 29.815 | 19.258 | 0.180 |
| RF-8 adjusted, scanned | 0.14603 | 29.815 | 19.313 | 0.180 |

Start at width 0.5 and twice the observed half swing for modulation.
Correct the center by the measured offset and scale depth by the ratio
of target to rendered amplitude. This gives width **0.29794**, modulation
**0.35976**, rate **0.14650 Hz** and no vibrato. The fitted recording
spans approximately 10.54–49.05%. The [factory translator](../../build_support/factory.rs)
currently centers LFO PWM at 50%. Check several labeled depth settings,
including zero and full scale, before mapping one slider to both center
and depth across programs. A longer repeat would separate LFO frequency
error from the sine shaper's contribution to the fit.

## Reproduction

Place Synth PWM long 1.wav, Synth PWM long 2.wav and Synth PWM long 3.wav
in one directory. Use the mono 48 kHz, 16-bit versions. The optional
CSV destination must be new. Recordings and traces stay outside Git.

```sh
cargo test --locked --example calibrate_pwm
cargo run --locked --release --example calibrate_pwm -- local/references/Legowelt_JP8 local/pwm-cycles.csv
```

Measure from 0.05 to 6.75 seconds. Smooth with a 15-sample Hann window,
difference seven samples apart and refine opposite slope peaks by local
parabolic interpolation. Rising-to-rising intervals give pitch relative
to 130.813 Hz. Time to the intervening falling edge divided by the period
gives duty. Keep the signed polarity and reject intervals outside ±12%
of the nominal period. Require at least 95% coverage. Each capture yielded
877 cycles and each render 876.

Search 1–4 s for exponential recovery, 5.5–6.5 Hz for vibrato with linear
pitch drift, and 0.10–0.20 Hz for the slow width cycle. Solve the linear
terms by least squares at every trial. These windows were chosen after
screening the captures. They are specific to this series. Reported digits
support repeatability and do not establish hardware measurement precision.
