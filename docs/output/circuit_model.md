# JP-8 audio output stage

[Hardware evidence and overload](hardware_evidence.md) · [Verification](results.md) · [Panel board B](../../src/output_stage.rs) · [Passive loads](../../src/output_stage/network.rs) · [Amplifier response](../../src/output_stage/driver.rs)

## Routing and scope

Trace [Roland JP-8 service notes, second edition, sheet 19](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=19).
This is Panel Board B, OPH126, PCB 052H272, followed by Panel Board A
and the OPH139 level select board. Follow the electrical U, L and MIX
signals at BJ2. The JK11/JK12 captions on the right of the scan appear
interchanged relative to these nets. The [owner's manual, printed pp. 4–5](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=5)
identifies the physical connectors and switch functions.

```text
TP6 A–D → IC1 pin 7 → R40 ─┐
                           ├─ TR4/TR5 → VR1 tops → R34/R35 → IC2 pin 1 → Phones
TP6 E–H → IC1 pin 1 → R39 ─┘             │
                                         └ VR1 wipers
                                              ├ R26/R27 → IC2 pin 7 → Mix
                                              ├ R29 → IC4 → Upper and XLR
                                              └ R28 → IC3 → Lower and XLR
```

[Whole mode, printed p. 11](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=12)
has eight voices, identical Upper and Lower signals and no action from
VR2 Balance. TR4/TR5 conduct and TR3/TR6 are open in the model. VR2
therefore has no wiper contribution. Ideal low-impedance IC1 outputs
make its fixed track loads negligible. The two identical driver chains
can be represented by one state for each matched node. Both jack loads
are retained. A stereo host receives the same signal on both channels.
For Split and Dual see [VR2 and separate part drivers](../keyboard_modes.md).

## Current sums and the volume law

The [voice output](../../src/amplifier/output.rs) includes the TP6
load from R166 and the 68 kΩ summing input. It integrates IC29 slew,
linear response and rail holds together with IC1's 47 kΩ / 22 pF
feedback. Each voice contributes a signal in
signed bus volts. Sum the four contributions on each side and apply
each IC1 half's swing and slew limits separately before connecting
the two 15 kΩ resistors R39/R40. The common source has open-circuit
voltage S = (U + L)/2 and resistance 7.5 kΩ.

VR1 has two 50 kΩ linear gangs. Each wiper feeds two 68 kΩ virtual
grounds, one at its own driver and one at the Mix summer. R34 and R35
are additional 68 kΩ loads at the tops. With travel x in [0,1] and
resistances in kΩ, use the following reduction.

```text
B = (50 x) || 34
T = 50 (1 − x) + B
Z = (T || 68) / 2
Vtop = S Z / (7.5 + Z)
Vwiper = Vtop B / T
```

The grounded wiper mutes the line path at zero. Potentiometer loading
changes the top voltage even though the physical phones tap comes
before the wiper.

## Drivers and connectors

- **Mix** uses IC2 with two 68 kΩ inputs and R24/C15 at 68 kΩ / 22 pF.
  Its target is −2 Vwiper. **Line** uses one IC3 or IC4 half with
  matched 68 kΩ input and feedback, C16 or C18 at 22 pF. Its target
  is −Vwiper. R7–R9 each contribute 1 kΩ before the level switch.
  The 8.2 kΩ and 1 kΩ pad stays connected. The line load connects to
  the top or the tap. The two Thévenin sources see equal output
  resistance 1 kΩ || 9.2 kΩ. Their open-circuit voltage ratio is 9.2.
  C1–C3 on OPH139 have no clear values on the diagram and are omitted.
- **XLR** uses the first driver plus the second half of each 4556 as
  a unity inverter through the matched 68 kΩ resistors. Compute the
  differential output before applying two series 330 Ω resistors and
  C11–C14, read as 47 µF nonpolar per leg. For a floating receiver R,
  the passband divider is R/(R + 660 Ω) and the time constant is
  (R + 660 Ω) × 23.5 µF. Maintain the capacitor voltage across edits.
  The unbalanced switch has no effect on the XLR path.
- **Phones** uses the other half of IC2. R20/C5 give 47 kΩ / 22 pF
  and the target is −2 × (47/68) Vtop. R1 adds 47 Ω ahead of the
  Low, Medium or High selection (220, 47 or 0 Ω). Each earpiece
  then has 47 Ω in series. For equal loads E, the driver sees
  47 Ω + switch + (47 Ω + E)/2. Use 70 mA as a conservative
  symmetric drive budget. The actual current limit needs measurement.

[Roland's specifications](https://support.roland.com/hc/en-us/articles/201945109-JUPITER-8-Technical-Specifications)
list nominal 1 kΩ unbalanced and 600 Ω balanced outputs and 8 Ω phones.
Receiver settings in RF-8 are external loads. Their defaults are
10 kΩ for line, 600 Ω differential for XLR and 8 Ω per ear. The first
is a bridging-load assumption. The other two provide reference cases.

## Computation and limits

The part list gives 4558 and 4556. Use a [4558 proxy](https://xonstorage.z8.web.core.windows.net/pdf/nisshinbo_njm4558vte2_apr22_xonlink.pdf#page=2)
at 1 V/µs and ±13 V for IC1. A [4556A proxy](https://prod-parts-data.s3.amazonaws.com/NJM4556AM/datasheet/1_NJM4556AE.pdf#page=2)
gives 3 V/µs and ±13.5 V for IC2–IC4 at light loads. Use the 8 MHz
gain-bandwidth product and noise gain two for the inverter. These
proxies do not identify original production lots.

At four times host rate use a causal quadratic through the last three
input voltages. Let h = dt/τ, k = 1 − exp(−h), m = 1 − k/h and
d = target − previous. Integrating this polynomial against the RC
impulse response gives the feedback voltage increment

```text
Δy = k (previous − y) + m d + (k/2 − m) (d − d_previous) / h
```

Use the series −h/12 + h²/24 − h³/80 for the last coefficient when
h < 0.001. Sharp steps may briefly overshoot the fitted input. Limit
driver increments to slew × dt and then bound the voltage. This is an
endpoint approximation in overload. For XLR subtract the low-pass
state from the drive to obtain the coupled signal. All four monitor
paths continuously fill independent FIR histories. Only the selected
path needs a dot product at host rate.

The optional [Lynx reference](hardware_evidence.md) adds residual
voltage to Mix and XLR after decimation, before host gain and limiting. Use a single
fixed voltage scale such that one 3 Vpp TP6 source, full Volume and a
10 kΩ direct Mix load yield a low-frequency peak of 0.32 before limiting.
The separate digital phones monitor gain follows Volume so the control
remains useful on this route. Zero Volume immediately mutes every
monitor. Physical connector tests bypass these host conventions.

Pending measurements include FET on-resistance, pot tracking, cable
capacitance, output offsets, distortion, clipping symmetry, crosstalk,
noise and jack impedances versus frequency. The model assumes ideal
switching, matched resistors, purely resistive loads and stiff supplies.
