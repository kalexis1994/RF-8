# RF-8 validation plan

The [JP-8 service adjustments, pp. 24–30](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=24)
provide a starting set of independent measurements. These are targets for
simulation and reference captures. None of the analog readings below has
been measured on an original instrument in this project.

See the [oscillator experiments](vco/thermal_and_reset.md),
[filter experiments](vcf/hardware_evidence.md),
[amplifier tests](vca/hardware_evidence.md),
[envelope tests](envelopes/results.md) and
[LFO checks](lfo/results.md) for simulation results.

## Circuit targets in dependency order

| Priority | Reference | Observable | Experiment and current gap |
| --- | --- | --- | --- |
| 1 | p. 39, KCV | Pitch slope and offset per VCO | Run two-point tuning independently for 16 oscillators. Log cents at all intermediate keys and compare the two DAC profiles. [Controller tests](controller/results.md) cover both resolutions and the multiplexed holds. Measure TP1, TP2, switch apertures and KCV settling. The earlier PROM routine remains open. |
| 2 | p. 26 §§7–10 | Center pitch and three-octave excursion | Separate zero-depth bias, full envelope depth and cross modulation at panel 5. Use the specified low-frequency sync condition. The nominal model reaches an eightfold ratio at the high plateau. |
| 3 | p. 26 §11 | 30 µs pulse space at C2 in the prescribed setup | Measure edge times in seconds and check the documented inversion on later units. At 48 kHz this space spans 1.44 samples. Measure fractional edges before decimation. |
| 4 | p. 27 §12 | 10 V peak-to-peak at TP4 for each oscillator alone | The [mixer tests](mixer/results.md) cover isolated pulses, phase, controller response, saw resets and output slew. Capture both LM voltages and module TP4 through a full balance sweep. |
| 5 | p. 27 §§13–17 | VCF tracking, width, contour depth, tuning and resonance | Use the prescribed order. Compare the C2 and C4 periods, then test both slope taps and the resonance decay trace. The [filter tests](vcf/results.md) cover complex gain, pulse decay, tuning and nonlinear integration. A calibrated TP6 trace remains open. |
| 6 | p. 28 §§18–19 | 3 V peak-to-peak level target and small gate-induced DC shift | The [TP6 tests](vca/results.md) check gain at both taps and null a simulated gate offset. Measure LM-39 and TP6 together on a documented unit. |
| 7 | p. 28 §20 | [ENV 1 at TP8 and ENV 2 at TP7](envelopes/results.md) | Measure 10%, 50%, 90% and peak times with the documented gate, then early release and retrigger. Track the nominal 5 s and trim 6 s cases separately. |
| 8 | p. 29 §§21–24 | LFO delay, pitch modulation, filter depth and noise | The [controller checks](lfo/results.md) cover the 4 s onset, two-octave pitch excursion, TP5 midpoint and noise sampling. The [noise checks](noise/results.md) cover TP4 level, range, gain regulation and TR7 routing. Verify TP8, LM-26, IC3, C90 and acquisition on hardware. |
| 9 | p. 19 and owner’s manual pp. 4–5 | Mix, Upper/Lower, differential XLR and phones | [Output stage tests](output/results.md) check the loaded Volume law, switches, coupling and limits. [Output evidence](output/hardware_evidence.md) covers one noise report and IC29 overload estimates. Capture simultaneous BJ1 and BJ2 signals with known loads, grounding and meter settings. |
| 10 | p. 29 §26 and owner's manual pp. 24–25 | FSK and memory | Use authorized data dumps. Change one slider at a time, preserve raw bytes and require encode/decode round trips before writing banks. |

## Measurement protocol

1. Record board identifiers, ROM version, tuning state, part, assignment mode,
   controls, note sequence, sample rate and test point. Preserve the unprocessed
   reference and a checksum locally. Label every trace as hardware, simulation
   or RF-8 render.
2. Start with a single held note on each voice. Separate test-mode A–H cycling
   from normal assignment. Compare waveform polarity, steady frequency, RMS,
   DC, harmonic ratios and time to settle. Report aggregate and worst voice.
3. Sweep each parameter at fixed input, then repeat with a second interacting
   control. Prioritize sync with cross modulation, filter resonance with drive,
   and key follow with envelope timing. Fit one subset and reserve other keys
   and settings for validation.
4. For listening checks, align onset and match loudness only on copies.
   Retain raw signal levels for the gain comparison. Avoid effects and stereo
   widening. Report model errors separately from uncertainty in the reference.
5. Run the same MIDI trace with different block boundaries. Require identical
   samples for the same build and sample rate. Compare resampled spectral and
   timing metrics across rates. Avoid claiming hardware equivalence from host
   tests alone.

## Current regression coverage

`cargo test --locked` checks all factory sounds at 44.1, 48 and 96 kHz, state
rejection and round trips, voice stealing and sustain, automation offsets,
clock equivalence, block boundaries, key order after removal, bounded samples
under extreme settings and relative stopband attenuation. The original
[host test](../integration/rackforge-core/rf8_midi_clock.rs) separately
checks the unpacked Wasm through RackForge with a 128-frame block size.
