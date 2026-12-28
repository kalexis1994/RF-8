# JP-8 source mixer

[Measurements and tests](results.md) · [Control solver](../../build_support/mixer_control.rs) · [Voice circuit](../../src/mixer.rs)

## Scope and revisions

The [owner's manual, printed p. 18](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=19)
describes a continuous blend with equal contributions at noon, feeding
the HPF. The [voice schematic, sheet 12](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=12)
shows two independently controlled current sources at the same virtual
ground. TP4 on the **module** is the resulting audio voltage. TP4 on
the **controller** carries noise upstream of the waveform selector.

```text
Balance → IC18 → R100/C15 → IC2 → LM23 and LM25 (one pair per four voices)

IC7  → R36/R37 → IC8  ← TR5  ← VR13 ← LM23
                     ↘
                       IC24 → module TP4 → IC26 HPF → IR3109
                     ↗
IC14 → R85/R91 → IC15 ← TR12 ← VR15 ← LM25
  └─ → R102/R104 → IC18 X-MOD → VCO-1 pitch
```

Each controller stores one C15 voltage. Each of the eight voices has
separate level trims and a C43 voltage. The VCOs supply absolute
selector voltages before their level stages. Pitch cross-modulation
still takes its signal before VR15, including at full VCO-1 balance.

[Roland's change notes, p. 37 §9](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=37)
give equal center levels and symmetric movement as the goals of the
revision from serial 202100. The [replacement guide, p. 38](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=38)
specifies moving R21 to ground on the surviving early controller.
**Mixer Board** offers Late and Early for both groups, plus Match Noise.
The latter uses the two existing noise revision choices to infer the
installed controller pair. When the boards differ, only the surviving
early mixer gets the R21 change. The rest of its resistor network stays
early. This choice affects the mixer independently of VCF calibration.

## Control voltage and diode feedback

[Early IC2 on sheet 11](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=11)
and [late IC2 on sheet 36](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=36)
use the following values. Resistances are in kΩ.

| Part | Early | Late |
| --- | ---: | ---: |
| R19 / R18 | 47 / 150 | 39 / 120 |
| R17 / R16 / R14 | 68 / 22 / 100 | 56 / 27 / 150 |
| R20 / R21 | 10 / 1000 | 330 / 47 |
| R23 / R25 / R26 | 22 / 0.1 / 100 | 120 / 39 / 220 |
| R24 | 47 | 12 |
| R21 return B | −15 V | 0 V |

R25 on sheet 11 is read as 100 Ω. Verify this value and the installed
board changes before fitting a particular keyboard. Use a linear
0–5 V command U, like the other held controller voltages in RF-8.
Assume ideal op-amp inputs and use the −15 V rail at the lower returns.
With R100 = 1 kΩ and C15 = 10 µF, the capacitor sees both IC2 paths.

```text
G = 1/R100 + 1/R19 + 1/(R20 + R21)
C15 target = (U/R100 + B/(R20 + R21)) / G
τ = C15 / G
P = (V(C15) R21 + B R20) / (R20 + R21)
```

The time constants are 9.782 ms early and 9.725 ms late. On reset
start at the current target. During automation retain the voltage and
use its exact exponential endpoint with a midpoint estimate for IC2.
With the diode disconnected the first output would be
R17(15/R18 − V(C15)/R19). The second would be P(1 + R23/R24).
For each feedback network, let Q be the inverting input voltage
(0 or P), F the direct feedback resistor, S the series resistor and
L the pull-down resistor. For a trial diode drop d solve

```text
anode = Q + d
output = open_diode_output − F × I(d)
(output − anode)/S = (anode + 15)/L + I(d)
```

The [build solver](../../build_support/mixer_control.rs) bisects this
equation using the shared [1S2473 approximation](../../build_support/switching_diode.rs).
The resulting LM voltages are tabulated at 10 mV spacing on the C15
axis, including the small negative early endpoint. DAC scanning, IC2
offsets and resistor spread remain unmeasured.

## Voice current and voltage

TR5 and TR12 are grounded-base PNPs. Use unity current transfer and
the same 25 °C emitter law as the [amplifier](../vca/circuit_model.md).
The resistance R is 22 kΩ plus the 0–10 kΩ trim. Tabulate R × I at
27 kΩ and translate the command by VT ln(R / 27 kΩ) for each trim.

```text
LM = 0.6 V + VT ln(I / 100 µA) + R × I
fraction = tanh((divider × selector_voltage + input_offset) / (2 VT))
IC24 target = 100 kΩ × (I1 × fraction1 + I2 × fraction2)
```

IC8 and IC15 invert the selected voltages into BA662 currents. IC24
inverts their sum. The two signal dividers use 100 kΩ and 470 Ω.
Include the parallel 100 kΩ + 330 Ω X-MOD path at IC14. Both 4052 selectors span 15 V on sheet 12.
Use 125 Ω in series with each selected input, the typical maximum
on-resistance at 25 °C from the [TI CD4052B electrical table](https://www.ti.com/lit/ds/symlink/cd4052b.pdf#page=6).
This proxy omits channel spread, the signal dependence of resistance,
leakage and channel capacitance. The original part vendor is unknown.
Approximate the source resistance of ramps, triangle and sine as 10 kΩ.
Use 4.7 kΩ in parallel with 10 kΩ for the high pulse plateau. Integrate the high and low currents by duty within
each substep. Triangle, sine and noise use the substep mean voltage.
Their within-step curvature remains an approximation.

For a positive saw at zero offset the differential pair response is
concave. Applying it to the mean voltage overestimates current. The [selector](../../src/oscillator/selector.rs) retains
the actual rise, flyback and sync timing. The [input stage](../../src/mixer/input.rs)
integrates normalized pair current along this trajectory. For slope
a = divider / (2 VT) and bias b = offset / (2 VT), use the primitive

```text
F(v) = (ln cosh(a v + b) − ln cosh(b)) / a
```

A separate integration reuses the oscillator's sync intervals without
changing either oscillator state. This preserves the existing limit on
repeated partial resets at ultrasonic rates. On a single rising segment
with normalized span w ≤ 0.04, use the midpoint value y = tanh(a v̄ + b)
and its second-order correction −y (1 − y²) w² / 12. The output stage
receives a held mean current. It does not resolve the ordering of two
edges inside the same substep.

For noise the four selected IC14 inputs load the shared [controller](../noise/circuit_model.md)
even when notes are idle. Their combined 12.581 kΩ load gives a
0.92637 divider after R7 and a C1 corner of 13.31 Hz instead of the
open-output 1.59 Hz. TR7 remains upstream. Ignore clamp loading on C1. The X-MOD pitch depth keeps its own service
calibration for the oscillator waveforms.

## IC24 transient response

R130 and C43 form a 100 kΩ / 10 pF feedback network with τ = 1 µs.
Use [TI TL082-N, electrical characteristics](https://www.ti.com/lit/ds/symlink/tl082-n.pdf#page=3)
as a proxy at ±15 V. The typical slew rate is 13 V/µs. Typical output
swing into 10 kΩ is ±13.5 V. Neither specification identifies the
installed JP-8 part or its actual load.

The [output stage](../../src/mixer/output.rs) solves
dV/dt = clamp((target − V)/τ, −13 V/µs, +13 V/µs).
For an initial error above 13 V, integrate at constant slope until
the error reaches 13 V or the output hits a rail. Otherwise follow the
[RC exponential](../../src/rc_feedback.rs). For an out-of-range target,
solve the time of rail contact and hold there for the remaining interval.
Integrate the area of each segment for the filter input and retain the
endpoint for the next substep. Assume immediate release from saturation
when the current reverses. Internal overload storage, asymmetry and
input-stage recovery still need bench data.

Preserve DC into the [HPF](../vcf/circuit_model.md).
The filter interface uses five volts per unit. Downstream coupling
capacitors remove DC.

## Calibration

Follow [service adjustment 12, p. 27](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=27).
Isolate each VCO at A2 and set its pulse swing to 10 Vpp at module
TP4. Compute the required bias from the plateau current fraction and
R130, then invert the emitter law. Bound the result to the physical
trim range. The early R21 retrofit can reach the 10 kΩ stop on VR15.
No digital gain correction follows the trim.

RF-8 recalculates nominal service trims when choosing a different
controller. [MixerCalibration](../../src/mixer/calibration.rs) accepts
explicit VR13 and VR15 resistances and signed differential offsets in
µV per voice. Install in A–H order with `Rf8Processor::set_mixer_calibration`.
Explicit settings survive patch recall and resets. They belong to the
instrument. Only Mixer Board is added to patch state v12, at index 60.
