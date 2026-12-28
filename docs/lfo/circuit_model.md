# JP-8 LFO and modulation paths

[Verification and calibration](results.md) · [Rust controller](../../src/lfo.rs) · [Waveform generation](../../src/lfo/oscillator.rs)

The LFO core follows the [revised module controller, service sheet 36](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=36).
Compare [sheet 11](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=11)
before applying the same values to earlier instruments. The absolute levels
below are computed from the drawing and explicit assumptions. No original
instrument traces were available to fit these networks.

## Shared clock and selected waveform

[Panel A, sheet 16](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=16)
routes the upper and lower signals through TR12 and TR13. The
[owner's manual, printed pp. 17–18](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=18)
describes one common rate indication in Whole mode and independent rates
in Dual and Split. RF-8 implements Whole with one continuously running
upper source for all eight voices. The two four-voice VCA controllers
still process it separately. Dual and Split require additional patch,
keyboard and modulation state.

```text
TR11 → IC8 / C8 → TR10 → IC7 comparator → square and IC8 feedback
                     ├─→ D9 / D10 → sine
                     └─→ IC6 / TR9 + comparator → ramp
IC4 (Late) or IC3 (Early) noise → TR7 / C4 clocked by TR6 → held voltage
four taps → IC5 → IC6 → AL-8 → panel A → AL-9 → IC16 → LM-26
                                                     ↑
                    gate edge → IC17 / C20 → TR24 → TR23
```

The oscillator state is the buffered triangle voltage. R53 (39 kΩ)
drives R46 (10 kΩ) in parallel with R47 (47 kΩ). Assuming a 10 Vpp
square after the R48/R47 inverter implies ±13.465 V at IC7. R64 (33 kΩ)
and the 15 kΩ resistor at the comparator input give a trip magnitude
of 4.2078125 V. Treat TR10 offset as canceled, assume symmetric rails
and ideal thresholds, and keep excess time when a threshold falls
between two samples.

```text
steering = tanh((13.465 V / 48) / (2 kT/q))
bias     = 4 × trip × 47 nF × requested_hz / steering
dV/dt    = ±bias × steering / C8
```

R66/R67 form the 47 kΩ / 1 kΩ input attenuator. RF-8 uses the existing
[BA662 differential law](../../src/bipolar.rs) at 25 °C. The bias follows
the host's frequency command in log current through R73/C9, modeled as
a loaded pole of 248.2 µs. See the [controller loading calculation](hardware_evidence.md).
The inverse used above preserves the panel units in Hz.
The raw slider law, TR11 temperature drift, comparator switching time and
positive/negative current mismatch remain unmeasured.

## Waveform conversion

The equations use the sign after the IC6 and IC16 inversions.

- **Square.** The comparator divider sets the two ±5 V reference levels.
- **Sine.** The triangle drives R56 (100 kΩ), R49 (15 kΩ) and antiparallel
  D9/D10. Solve the node current balance, then multiply by
  (1 + 56/4.7) × 100/94 for IC7, R52 and the IC6 summing input. The
  [build script](../../build_support/lfo_tables.rs) stores 1025 positive
  points and reflects the result for negative voltages. The
  [diode approximation](../../build_support/switching_diode.rs) reuses
  the low-current [component evidence](../vca/hardware_evidence.md).
  Device matching and the actual saturation current are unknown.
- **Ramp.** R57/R58 (68 kΩ each), R59 (39 kΩ), R61 (150 kΩ), R65
  (150 kΩ), VR2 and TR9 combine the comparator and the two triangle
  slopes. Let g = 39/68, p = 150/218, b = 39/(150 + VR2 in kΩ), Q be
  the comparator magnitude and x the triangle. On the rising leg TP5
  is −g x − b Q. On the falling leg it is [p(1 + g + b) − g] x + b Q.
  Matching the segments at the negative trip gives about 55.75 kΩ on
  VR2. The positive trip resets the ramp. Apply 100/94 for the following
  stage. Finite switch resistance can change the midpoint and curvature.
- **Sample and hold.** The falling IC7 edge drives TR6 through C7. Model
  the [aperture](hardware_evidence.md) as 447.0 µs with a 150 Ω switch
  charging C4 (68 nF). TR7 samples the upper controller before
  output coupling. The [noise board](../noise/circuit_model.md) supplies
  white from early IC3 or the selected range from late IC4. Hold ideally after acquisition, apply
  the −5/+10 V clamp and the approximate 100/(47 + 2.2) gain. Both
  bandwidth and clock phase affect successive samples. Initial voltage
  is zero until the first falling edge. Aperture, switch resistance,
  leakage and charge injection need measurements. The model integrates each overlapping
  192 kHz noise interval during the aperture.

All taps run from the same triangle. The held voltage keeps updating
while another tap is selected. Model IC6 feedback R48/C89 with a 100 µs
pole, using the segment midpoint and splitting at each comparator edge.
Limit the summing amplifier target to the estimated comparator swing.

## Delay and common gain

The [service procedure, sheet 29 §21](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=29)
describes the onset of audible pitch motion near four seconds at maximum
delay. RF-8 interprets the knob in seconds to onset. Zero bypasses the
delay. Smooth edits through the R148/C21 loaded equivalent of 250.2 µs.
A transition from no held gate to at least one starts the delay. A chord
addition leaves it running. Pedal-held gates count. A new articulated
arpeggio step starts another delay. These trigger rules are provisional.

Represent the C54/TR27 pulse as an instantaneous reset to an assumed
+10 V at controller TP8. This test point differs from the ENV-1 TP8 on
a voice module. After the pulse assume the negative reference reaches
IC17 through R154/R144/R143 and R141/R142 feed back the buffered voltage.
With effective capacitance C20 = 68 nF and constant bias, integrate

```text
dV/dt = −(I / C20) × tanh((V / 151 + 15 V / 116) / (2 kT/q))
```

The hyperbolic sine of the argument decays exponentially. Fit the rate
to cross −0.6 V at one delay unit. Use the resulting TP8 trajectory to
solve TR23 emitter current through R145 (47 kΩ) with the shared junction
model. Estimate the nominal current from 5 V across R223, R119 and the
two 271 kΩ paths in parallel, divided by the IC16 steering fraction.
Clamp at that current. Tabulate gain over two delay units. No dynamic
solver runs in the audio callback. The reset voltage, pulse width, D18
clamping, effective loading and fade after onset need hardware traces.

## Destinations

The [auxiliary pad](hardware_evidence.md) taps the signal before IC16
and provides an independent performance input to pitch and cutoff.

IC16 sees the 470 Ω / 68 kΩ input divider. Scale its differential transfer
to unity at a 5 V input peak and multiply by the delay gain. The resulting
LM-26 signal goes to PWM and the [existing VCA path](../vca/hardware_evidence.md).
The revised IC14 and IC15 networks each use a 270 kΩ / 1 kΩ divider and
another normalized differential transfer. Full square pitch depth gives
±12 semitones. The selected VCO routing and existing pitch input filter
still apply. CC1 adds up to one semitone at the reference swing. Filter
depth follows the existing [§23 fit](../vcf/results.md).

Smooth panel pitch depth through R116/C17 and PWM amount through R114/C22.
Use the controller's 10 ms settling model for filter modulation depth.
Envelope and manual PWM selection remain independent of LFO delay. Actual
control-current offsets and gains around VR6 and VR7 are represented by
the service endpoints. The VCF calibration switch affects the filter span
only. The earlier controller's complete modulation path remains open.
