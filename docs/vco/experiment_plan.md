# VCO experiment 001 • acceptance plan

## Frozen target

RF-8, nominal JP-8 in the later 14-bit family, serial range 282880 onward,
PROM 3.2 family, warmed and trimmed (service p. 25 specifies at least 30
minutes). The experiment ends at the selector and the normalized dry mix.
Assume high impedance observation and no effects. No physical unit, loading
trace, temperature series or verified ROM is available. Firmware timing,
trimmer distributions and component tolerances stay open.

Use [RACE at 63600d2](https://github.com/kalexis1994/rackforge-race/tree/63600d22946ac54199de1037cae468b18a9e4f72),
especially circuit gates C1–C7 and the memory/initial-condition rules.
[Source identifiers and scan hashes](../reference_library.md) apply throughout.
The module sheet is p. 12 of the 50-page scan, applicable changes pp. 32–39.
The 0.2.0 negative control is commit 0addf8b. Its maximum positive ratio at
half cross modulation was 1.49. Its minimum manual duty was 6%.

## Plan before implementation

Use one deterministic run per scene, no offsets, sample alignment changes or
level matching. Limit each offline case to two seconds of simulated time per
rate and 64 MiB scratch. Fail the relevant check on non-finite results or a
missing scene. Preserve failed measurements. Re-run from the same initial
conditions at 44.1, 48 and 96 kHz. Keep numerical and physical evidence apart.

| Area | Positive case | Reserved checks and rejection rules |
| --- | --- | --- |
| Charge and pitch | A=442 service reference, 221, 884 and 3536 Hz from section 6 | Check 110.5 and 1768 Hz independently. Count fractional reset times. Error below 0.01 cent relative to ideal current, below half a 14-bit pitch step plus 0.01 cent against equal temperament. |
| DC and cross modulation | Section 10, 10 V at half depth after settling gives a factor of eight | 0 V must give unity. Check both signs at 5 V and the feedback RC step against an exponential. Reject relative error above 0.001. |
| Pulse and sync | Section 11, C2 with A=442, 30 microsecond space, and section 12 nominal 10 V span | Integrate pulse area with arbitrary edge placement. Reject over 0.2 microsecond width error. Compare asynchronous resets against independent substep quadrature. |
| Numerical reference | Direct high-resolution integration of the reduced circuit, starting from a declared capacitor voltage | Include a mid-step sync and a narrow pulse. Require worst interval mean error below 5 mV for the piecewise paths. Check diode-node KCL residual below 5 nA on a separate voltage grid. |
| Memory | Separate gate and oscillator states, block subdivision invariance | No forced restart on voice reuse. Check state migration and unchanged host clock test. |
| Cost | RackForge Wasm, 8 notes, 128 frames, 1000 blocks, baseline and oscillator sync | Log observed ratios. Target below 1 on the local machine. This is a throughput check only. |

## Starting matrix

| Block | Initial status | Main risk |
| --- | --- | --- |
| Pitch | Functional pitch, no converter | Temperament, units and modulation index |
| Cores | Ideal phase, restarted on note | Retrigger and sync coherence |
| Shapers | Ideal curves | Relative phase, harmonics and DC |
| Modulation | Linear bipolar | Wrong sign and depth |
| Analog audio | Unmeasured for all blocks | No claim of physical equivalence |
