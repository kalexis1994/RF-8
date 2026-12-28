# JP-8 module controller noise

[Hardware evidence and calibration](hardware_evidence.md) · [Simulation results](results.md) · [Controller clock](../../src/controller_noise.rs) · [Circuit](../../src/controller_noise/circuit.rs) · [Sample and hold](../lfo/circuit_model.md)

## Hardware evidence

Roland's [controller revision notes, p. 37](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=37)
identify the board used from serial 202100. The **Noise Board** switch in
RF-8 selects the noise section alone. A replaced controller may differ
from the serial number. Inspect IC3 and VR1 when identifying a recording.

| Node | [Early, sheet 11](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=11) | [Late, sheet 36](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=36) |
| --- | --- | --- |
| TR8 | Selected 2SC945, emitter fed through R45 | Same source, different load |
| IC3 | TL082 with VR1 in series with R31 | BA662 with TR33 gain control |
| NORMAL audio | IC3 white through TR5 | IC4 with TR5 conducting |
| LOW audio | Separate IC4 inverter through TR4 | IC4 with TR4 conducting |
| TR7 input | IC3 white in either range | IC4 before C1 in both ranges |
| TP4 | AC-coupled and protected output | Same output with SW1 service mute |

The [noise procedure, p. 29 §24](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=29)
sets VR1 using the dense part of the NORMAL trace at TP4, about 5 V peak
to peak, then checks LOW for clipping. The earlier schematic's 10 V
annotations give no statistical definition. RF-8 uses the service procedure
for its reference and assumes the dense region spans six standard
deviations. Applying the same reference to the later automatic circuit
is a modeling decision. Actual maxima depend on bandwidth and duration.

## Excitation and time base

TR8 has its base and collector grounded and its emitter biased through
1 MΩ from the positive supply. RF-8 represents the reverse-biased junction
by broadband fluctuations. Four centered uniform variates from a mixed
64-bit word approximate a zero-mean unit-variance source at 192 kHz.
The distribution has bounded tails. Its density, avalanche statistics,
temperature dependence and the source impedance are unmeasured.
C5 sees a nominal 15 kΩ load with 1 µF, giving a 10.61 Hz high-pass.

The two controllers use different deterministic sequences. Each feeds
four voices continuously, including idle intervals. The upper controller
also feeds the common Whole-mode LFO. The [clock](../../src/controller_noise.rs)
integrates audio voltage over each of the four voice substeps. The
[oscillators](../../src/oscillator.rs) use those values for both source
mix and cross-modulation. TR7 instead integrates the original intervals
over the actual opening of the switch, including edges inside a frame.
No host-rate random redraw occurs. A change of range or revision reaches
the circuit on the next 192 kHz tick. Inactive revision-specific memories
are frozen. Switching revisions live is an RF-8 comparison feature.

Each first-order pole uses retention `a = exp(-dt / RC)`. A unit-variance
independent input produces RMS `sqrt((1-a)/(1+a))`. For cascaded poles
with retentions a and b, multiply the two RMS factors by
`sqrt((1+ab)/(1-ab))` to account for correlation. The reference drive
uses this discrete-time normalization before AC coupling. Host resampling,
downstream filters and the finite simulation bandwidth affect audio RMS.
The NORMAL corner quoted below describes the analog network. The discrete
pole and interval averaging introduce error near the top of the band.

## Early controller

The TL082 first stage inverts by 470/15. The second inverts by
`470000 / (2200 + VR1)` with resistance in ohms. Its 1 µF C86 has
the same series resistance. RF-8 uses 23.5 kΩ as a provisional setting
for the 47 kΩ linear trim, giving a 6.19 Hz coupling corner. Both
amplifiers use a single-pole approximation based on the
[TI TL082 typical 3 MHz gain bandwidth](https://www.ti.com/product/TL082)
divided by their noise gain. The nominal poles are about 92.8 and
155.5 kHz, so their high-frequency behavior is only approximate.
VR1 changes gain, coupling and bandwidth together.

IC4 continuously inverts white by 220/10 at DC. The feedback pair
R32 and C2 (220 kΩ and 10 nF) gives a 72.34 Hz pole. Changing range
selects between two existing nodes. TR7 always sees the white node,
even when the mixer receives the inverted low-pass signal.

## Revised controller

The [gain loop](../../src/controller_noise/regulator.rs) detects the IC3
buffer ahead of C86. Positive current through the diode and R214 (39 kΩ)
charges C90 (10 µF). R215 (1 MΩ) pulls it toward −15 V. The discharge
constant with the diode off is 10 s. The conducting small-signal limit
with an ideal diode is about 375 ms. Neither value is the closed-loop
settling time. The input to the detector remains independent of RANGE.

The [build script](../../build_support/noise_diodes.rs) solves the series
resistor and [provisional 1S2473 curve](../../build_support/switching_diode.rs)
by bisection. Its two tables cover 0–16 V with 15.625 mV spacing.
The audio thread interpolates the forward drop and advances C90 by
net current times the tick duration divided by capacitance. Reverse
leakage is ignored. A nominal IC3 RMS of 0.66754 V gives an estimated
equilibrium near −0.86212 V by averaging diode current over the sum of
four uniforms and balancing R215. The model starts at this bias.

The TR33/R33 bias control uses a provisional fractional slope of −4
per volt near the reference point, bounded to 0–6 times nominal current.
The BA662 drives R47 (470 kΩ) through a nonlinear differential pair.
[R34 and C6](hardware_evidence.md#why-the-low-level-changed) close a
separate feedback loop with a gain-dependent pole. Input and buffer
offsets are independently configurable. The ±12 V output limits
approximate headroom. The model omits detailed current-mirror errors,
slew and power-up settling. Input density and gain cannot be identified
separately from the service voltage alone.

C86 and R44 (1 µF and 47 kΩ) remove DC ahead of IC4. The feedback
network sets both the voltage gain and bandwidth.

| Range | Active feedback | DC gain after coupling | Analog pole |
| --- | --- | ---: | ---: |
| NORMAL | R31 100 kΩ in parallel with R32 1.8 MΩ and C96 68 pF | −2.016 | 24.71 kHz |
| LOW | R32 1.8 MΩ and C2 1 nF | −38.30 | 88.42 Hz |

C96 discharges through R31 during LOW. C2 holds its charge while
disconnected in NORMAL. Switch resistance, parasitic leakage and charge
injection remain open. Roland calls LOW pink. Each circuit has a
first-order high-frequency roll-off of about 6 dB per octave, with
additional low-frequency shaping from the coupling capacitors.

## Common output and calibration

C1 (1 µF) and R2 (100 kΩ) give a 1.59 Hz output high-pass. R7 (1 kΩ)
feeds D19/D20 at +10 and −5 V. The forward-drop model softens overloads
beyond the rails. TR7 is upstream of this protection. SW1 remains open
in normal operation. From 0.16.0 the four selected
[voice mixer inputs](../mixer/circuit_model.md) load the bus and raise
the C1 corner to 13.31 Hz with the 0.17.0 selector resistance. The tests in this chapter use the unloaded
reference. Service grounding, cables and probes remain outside the model.

[NoiseCalibration](../../src/controller_noise/calibration.rs) supports
separate TR8, VR1 and IC3 profiles in A–D and E–H order. The 0–4 source
ratio bound is a numerical guard. These settings survive resets and
patch recall. State v10 added Noise Board at index 58. State v11 adds
E–H Noise Board at index 59 with Follow, Late and Early encoded as 0,
1 and 2. Earlier states follow the first controller. The common Whole-mode
sample and hold always uses A–D. Mixer Board can follow these revisions when set to Match Noise. See [replacement and level matching](hardware_evidence.md).
