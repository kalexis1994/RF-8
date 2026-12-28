# RF-8 0.4.0 oscillator measurements

[Acceptance plan](refinement_plan.md) · [Controller](controller_model.md) · [Voice board](circuit_model.md)

These are software measurements. The reference is a separate integration
of the reduced equations. No hardware captures have been used.

## Feedback within a substep

The [reference](../../src/oscillator/coupled_reference.rs) samples the
selector at the midpoint of each fine interval, solves the diode node by
bisection, updates both RC responses and integrates charge. It uses neither
the generated waveform table nor the production reset routine. Each case
begins with zero sine feedback, 3500 Hz master pitch, a 1200 Hz base target,
7200 Hz slave, sync on and half X-MOD. Cross three selector types with three
slave phases and four initial master phases. This yields 36 scenes per rate.

| Host Hz | Worst pitch error, mV | Corrector disabled, mV | Worst phase error, cycles | Reference change, mV |
| ---: | ---: | ---: | ---: | ---: |
| 44100 | 0.605860 | 75.544491 | 0.00014087 | 0.010246 |
| 48000 | 0.509855 | 69.478157 | 0.00011925 | 0.009505 |
| 96000 | 0.129235 | 34.947288 | 0.00003060 | 0.004739 |

Reference change compares 4096 with 8192 steps per production substep.
The first implementation with a single IC13A interval mean failed at
44.1 kHz with 2.326706 mV on sine, slave phase 0.31 and a predicted reset
47% into the interval. Splitting the RC response at the reset passed both
limits. The negative control disables the corrector in the same build.
These local tests leave long-term locking, multiple resets at extreme
settings, actual reset pulse duration and analog alias comparisons open.

## Controller and shapers

- The service tuning example leaves a maximum error of 0.360107 cent across
  97 internal keys. This is against the fitted ideal pitch. The normal
  board retains the original test's maximum of 0.292969 cent at its five keys.
- Nominal LOW at A440 and centered fine yielded 3.934323, 7.870645,
  15.738625 and 31.485242 Hz at 16′, 8′, 4′ and 2′. The first attempt
  shifted a stored 2 Hz override by the DAC rounding error. Referencing
  overrides to the actual quantized 8′ code restored the original 2 Hz test.
- A 10 Hz sweep after one settling cycle at 48 kHz produced −4.148570
  to +4.133830 V on IC13A with −39.775 mV mean. IC5A produced 0.000521
  to 9.999479 V with 5 V mean. The off-grid junction current residual
  was at most 0.031036 nA. This measures interpolation accuracy only.
- In the earlier model (see [current results](../noise/results.md)),
  over one second at 48 kHz the controller noise RMS was 0.834 V in Normal
  and 0.942 V in LOW. The ratio of successive-sample difference energies
  was 0.01549. Across 44.1, 48 and 96 kHz the ratio stayed below 0.017.
- The original C2 pulse, three-octave X-MOD and synchronized range checks
  still pass. Re-run the [first experiment](results.md) at commit 788f3ed
  to reproduce its exact older settings.

## Host and reproducibility

Use the [build instructions](../../README.md#build-and-verify), then run

```powershell
cargo test --locked --release -- --nocapture --test-threads=1
rackforge-core stress package --preset alloy --voices 8 --frames 128 --blocks 1000
```

All 28 tests passed in debug and release. RackForge 269d7b42 reported
realtime ratios of 0.280 for Ember Brass and 0.288 for Alloy Sync over
1000 blocks of 128 frames with eight voices. The panel exchanged parameters
and program changes with 42 controls and eight programs. A local installation
of the package passed Night Reed and Alloy Sync smoke checks and the original
MIDI clock regression. The unpacked Wasm matched the compiled module.
State v2 remains 172 bytes.

## Outstanding physical checks

The [hardware evidence review](hardware_evidence.md) separates the TP4 pulse
calibration from the IC13A sine label and checks a measured diode curve.

Log serial, PROM, trims, temperature and probe loading. On a warmed board,
measure the 3 V and 8 V pitch errors per core, then reserve intermediate
keys. Compare KCV and LM-16 while toggling LOW and changing keys. Capture
the ramp, TR11A collector and IC13A pins 3 and 1 together to distinguish
fold asymmetry from diode loading. Check selector level separately from
TP4 with each VCO isolated. Measure reset width and residual voltage on
C6A/C23A under simultaneous sync and modulation. These traces would test
the open assumptions in RACE C1–C6. C7 has two local throughput scenes.
