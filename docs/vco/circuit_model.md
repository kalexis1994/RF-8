# JP-8 voice board oscillator model

[Experiment plan](experiment_plan.md) · [Results](results.md) · [Comparison projects](public_projects.md)

This model covers one A1/A2 pair on the [module drawing, p. 12](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=12).
RF-8 instantiates eight pairs. The design target is a warm, nominally trimmed
late instrument. Component identifiers refer to voice A. The physical model
ends at the waveform selectors. Audio centering, linear blend, decimation
and the subsequent filter are separate approximations.

## Pitch voltage and charge

- The [tuning addendum, p. 39](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=39)
  gives the two-point pitch law. Use the ideal one volt per octave slope.
  Choose an 8 V intercept at internal key 84. At 8′, MIDI 36 maps to key 12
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
  draws 4.42 µA. TR2A and TR8A discharge instantaneously in the model.

```text
frequency = reference_hz × 2^(filtered_volts − 4.75)
current = capacitance × threshold × frequency
charge_next = (charge + current × elapsed_seconds) mod (capacitance × threshold)
```

This reduction is equivalent to a phase accumulator at constant current.
The actual transistors, thermistor, linearity trims, comparator recovery,
capacitor leakage, finite flyback and charge injection remain uncharacterized.
No random detuning or independent thermal errors have been added.

## Waveform conversion

The ramp rises from 0 to 10 V. The comparator is high before the ramp
crosses the width threshold. VCO-1 also offers fixed 50% duty. Clamp the
variable threshold to a symmetric range inferred from the 30 µs space at
C2 in [section 11](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=26).
Interpret C2 as middle C with the 442 Hz setup. The limit is a duty ratio,
so the duration changes with pitch. The later TP4 polarity change and
actual controller taper still require measurements.

TR3A/TR4A and R34A/R24A/R25A form the triangle fold. Approximate the
folded voltage by 5 + 10 × |phase − 0.5|. IC5A with R27A/R28A/R29A
gives twice that voltage minus 10 V. The fast C16A feedback pole and
transistor mismatch are omitted.

For VCO-2 use the same ideal fold before the IC13A network. TR10A/TR11A
and R80A/R76A/R77A differ from the first fold. The true symmetry and
endpoints are unknown. At build time [solve the junction](../../build_support/oscillator_tables.rs)
of R79A, R89A, R81A and antiparallel D9A/D10A for 1025 phases.
The assumed diode saturation current is 2 nA with 45 mV effective slope.
These are provisional values for the pair of 1S2473 devices.

```text
0 = (fold − v)/120000 + (−15 − v)/240000 − v/47000 − 4e−9 × sinh(v/0.045)
```

Integrate the piecewise linear junction table, then apply the non-inverting
stage with R82A, R86A and C30A as direct signal plus ten times a 10 µs
low-pass state. The estimated peak is about 4.12 V at DC. The schematic
labels the output around ±5 V. Resolve the gap by measuring fold and diode
voltages before adjusting gain. The [10 V peak-to-peak check at TP4](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=27)
includes circuitry beyond these nodes.

## Cross modulation and sync

IC14A selects the VCO-2 waveform. R102A feeds IC18A (BA662) before the
audio level trim. VR10A adjusts the null and VR11A the depth. Preserve
the selector's DC level for this route. Saw and pulse span 0 to 10 V.
Sine and noise can have either sign. Convert the [section 10 calibration](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=26)
into 0.3 octave per volt at half travel. A linear depth taper through that
point is provisional. The three-octave ENV 1 endpoint follows section 8.

The TR6A, C17A and TR9A path triggers VCO-2 from VCO-1. Assume a full
slave discharge at each master wrap. Within each substep predict VCO-2
without sync for the cross input, advance VCO-1, then split the slave
waveform area at each master reset and correct its final charge. Complete
identical periods are evaluated once. Residual feedback error under fast
simultaneous sync and X-MOD requires a coupled reference simulation.

## Rendering and initial conditions

- Reset begins with zero charge, zero shaper and filter history and pitch
  initialized on first use. Unassigned voices start at MIDI 69. Oscillators
  run while gates close and retain their state on reassignment. Host reset,
  preset changes and all-sound-off reinitialize the engine.
- Two deterministic noise streams each feed four voices to approximate
  controller sharing on pp. 11 and 36. White noise is held for one host
  sample. Physical correlation, spectral shaping and LOW noise remain open.
- Integrate waveform area at four substeps per host sample. Subtract
  5 V from the unipolar audio paths and scale the mix by 1/5. A symmetric
  65-tap Blackman-windowed sinc adds eight host samples of group delay.
  This limits aliasing without guaranteeing alias-free modulation. The
  original analog mixer and loading are outside this experiment.
