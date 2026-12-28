# JP-8 voice board oscillator model

[Controller and tuning](controller_model.md) · [Results](refinement_results.md) · [Comparison projects](public_projects.md)

This model covers one A1/A2 pair on the [module drawing, p. 12](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=12).
RF-8 instantiates eight pairs. The design target is a warm, nominally trimmed
late instrument. Component identifiers refer to voice A. The physical model
ends at the waveform selectors. Audio centering, linear blend, decimation
and the subsequent filter are separate approximations.

## Pitch voltage and charge

This section describes the neutral profile. See the [thermal and reset
extension](thermal_and_reset.md) for the optional temperature-dependent
converter, per-core offsets and finite flyback.

- The [tuning addendum, p. 39](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=39)
  gives the two-point pitch law. The nominal slope is one volt per octave.
  The nominal intercept is 8 V at internal key 84. At 8′, MIDI 36 maps to key 12
  and MIDI 69 to 4.75 V. The intercept and MIDI mapping are conventions.
  Quantize note plus range to the nearest 14-bit code over 10 V. Extend
  linearly outside the DAC range for extreme host notes. Add fine, bend
  and routed modulation in equivalent input volts. Master tune defaults
  to 440 Hz and the workshop checks use 442 Hz.
- IC1A and IC9A sum the inputs. R46A and R47A are 100 kΩ. The 19 kΩ
  R6A/R58A plus the midpoint of 2 kΩ VR2A/VR5A and 10 nF C1A/C18A
  give a nominal 200 µs feedback time constant. Store a voltage per
  oscillator, use the exact RC endpoint for a held target, and use the
  mean of the endpoints to estimate the exponential current for the step.
- IC2 and IC10 use RC3046 arrays. Replace the trimmed current converter
  and temperature compensation with an ideal exponential. IC3A and IC11A
  integrate into C6A and C23A, each 1000 pF. The IC4A/IC12A threshold
  dividers R19A/R20A and R71A/R72A give 10 V from 13 V with 3 kΩ and
  10 kΩ. One reset removes 10 nC. A 442 Hz nominal oscillator therefore
  draws 4.42 µA. TR2A and TR8A discharge instantaneously with zero flyback.

```text
frequency = reference_hz × 2^(filtered_volts − 4.75)
current = capacitance × threshold × frequency
charge_next = (charge + current × elapsed_seconds) mod (capacitance × threshold)
```

The [per-core calibration](controller_model.md) fits offset and slope from
measured errors. The nominal profile reduces to a phase accumulator at
constant current. The thermistor, high-frequency curvature, comparator
recovery, leakage, finite flyback and charge injection remain uncharacterized.
The shipped profile contains no invented variation.

## Waveform conversion

The ramp rises from 0 to 10 V. The comparator is high before the ramp
crosses the width threshold. VCO-1 also offers fixed 50% duty. Clamp the
variable threshold to a symmetric range inferred from the 30 µs space at
C2 in [section 11](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=26).
Use the physical C2 key at 2 feet with the 442 Hz setup. The
[corrected scanned limit](../controller/service_sweep.md) is 3.1538%,
so the duration changes with pitch. The later TP4 polarity change and
actual controller taper still require measurements.

TR3A/TR4A and R34A/R24A/R25A form the triangle fold. Approximate the
folded voltage by 5 + 10 × |phase − 0.5|. IC5A with R27A/R28A/R29A
gives twice that voltage minus 10 V at DC. C16A across R29A gives a 1 µs
feedback time constant. Combine a direct and a filtered copy of the fold
around its 7.5 V bias. Both waveshapers retain state while unselected.

### VCO-2 loaded fold and diode pair

The [build-time solver](../../build_support/sine_shaper.rs) models TR10A
and TR11A with cancelling base-emitter voltages, negligible base currents
and a zero saturation voltage. Let x be the 0–10 V ramp and v the IC13A
pin 3 voltage. R77A sets the emitter current. R80A, R76A and R79A load the
collector. Solve both nodes together with R89A, R81A and D9A/D10A.

```text
active = (15/15000 − x/10000 + v/120000) / (1/15000 + 1/39000 + 1/120000)
fold = max(x, active)
0 = (fold − v)/120000 + (−15 − v)/240000 − v/47000 − 2 Is sinh(v/S)
```

The parts list on p. 12 specifies 1S2473. The [ROHM family sheet, Fig. 2](https://datasheet.octopart.com/1S2471-Rohm-datasheet-101927.pdf#page=2)
shows the 25 °C curve near 535 mV at 0.2 mA and 615 mV at 1 mA, read
approximately from the scan. This gives S = 80 mV / ln(5) and Is ≈ 4.23 nA.
The operating range is below the plotted currents. The manufacturer of
the original parts and the microampere characteristics remain uncertain.
The reference PDF SHA-256 is
`c27b37c72f759978af15b8d0fb77e48756831081e553a119f6cda1a20e67c6e2`.

Place a knot at the saturation boundary and tabulate 1024 linear segments
on each side. Integrate the interpolant and apply the IC13A direct path plus
ten times its 10 µs feedback state. Use the exact RC mean and endpoint for
each held input. At 10 Hz the result is about 8.28 V peak to peak. The
drawing indicates approximately ±5 V. At a hypothetical 10 V fold and
5/11 V junction the resistors supply about 5.48 µA to the pair while
the extrapolated diode law demands about 39.64 µA. Raising the digital
gain to force a match would hide that discrepancy. The
[10 V peak-to-peak check at TP4](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=27)
also includes level trims downstream of the selector.

## Cross modulation and sync

IC14A selects the VCO-2 waveform. R102A feeds IC18A (BA662) before the
audio level trim. VR10A adjusts the null and VR11A the depth. Preserve
the selector's DC level for this route. Saw and pulse span 0 to 10 V.
Sine and noise can have either sign. Convert the [section 10 calibration](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=26)
into 0.3 octave per volt at half travel. A linear depth taper through that
point is provisional. The three-octave ENV 1 endpoint follows section 8.

The TR6A, C17A and TR9A path triggers VCO-2 from VCO-1. Assume a full
slave discharge at each master wrap. The [coupled step](../../src/oscillator/coupled_step.rs)
predicts the master sweep from a free slave. If it crosses threshold, split
the slave waveform area at the discharge. For a single reset, integrate
C30A before and after the edge in order. Feed the revised selector voltage
back into master pitch once, recompute the reset location and commit the
final states. For multiple resets, combine repeated periods analytically
and use a single mean for the shaper. The work stays bounded.

## Rendering and initial conditions

- Reset begins with zero charge, zero shaper and filter history and pitch
  initialized on first use. Unassigned voices start at MIDI 69. Oscillators
  run while gates close and retain their state on reassignment. Host reset,
  preset changes and all-sound-off reinitialize the engine.
- Each [controller noise source](controller_model.md#controller-noise-and-vibrato)
  drives four voices with the selected feedback bandwidth.
- Integrate waveform area at four substeps per host sample. Preserve
  selector DC for the [source mixer](../mixer/circuit_model.md) and X-MOD.
  IC24 drives the filter before decimation. A symmetric 65-tap
  Blackman-windowed sinc adds eight host samples of group delay.
  This limits aliasing without guaranteeing alias-free modulation.
