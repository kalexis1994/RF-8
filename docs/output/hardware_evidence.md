# JP-8 output evidence and RF-8 0.19.0 verification

[Panel Board B model](circuit_model.md) · [0.18.0 baseline](results.md) · [TP6 model](../vca/circuit_model.md)

## One owner's readings

On May 21, 2011, [africantigercow, Gearspace post 88](https://gearspace.com/threads/roland-jupiter-8-roll-call-thread-for-jp8-owners.599447/page-3)
reported approximate noise levels from a JP-8 into a LynxTWO line input
with 0 dBFS at +20 dBu. Post 89 quotes the same readings. The
[LynxTWO review](https://www.soundonsound.com/reviews/lynx-studio-technology-lynx-two)
gives the professional input range and nominal impedances.

| Output | Reported | Assumed load | Conditional level | Conditional RMS |
| --- | ---: | ---: | ---: | ---: |
| Mix | −77 dBFS | 12 kΩ | −57 dBu | 1.095 mV |
| Balanced | −80 dBFS | 24 kΩ differential | −60 dBu | 0.775 mV |

The last two columns assume RMS metering relative to a full-scale sine.
Use 0.775 V × 10^((dBFS + 20)/20). A peak meter or another RMS reference
would change the conversion. The owner did not specify bandwidth,
weighting, integration time, patch, Volume, pad, wiring or serial number.
These are readings of a recording chain. They cannot separate the
instrument, ground currents, cabling and converter. The 3 dB difference
alone gives neither common-mode rejection nor signal-to-noise ratio.

### Reproduce the reference

Select **Audio Output → Output Noise → Lynx ref** and leave Volume above
zero. Use **Mix** with **Line kΩ** at 12 and **Line Pad** at 0 dB, or
**XLR** with **XLR Ω** at 24000. RF-8 applies monitor gain and a safety
limiter after the connector, so a DAW meter will read a different level.
The reference defaults to Off, including when migrating old patches.

The [residual model](../../src/output_stage/residual.rs) adds an equivalent
voltage after decimation. It assumes broadband noise with independent,
repeatable sources for Mix and XLR. Both advance while enabled and use
separate state from the [controller noise generator](../../src/controller_noise.rs).
There is no equivalent reading for Line or Phones. Changing the pad or
receiver scales RMS by the ratio of the new passband divider to the
reference divider. This extrapolation treats the whole reading as if
it came from the driver, including any converter noise. The XLR signal
retains its coupling poles. The residual only uses the resistive ratio.
Intermediate Volume settings leave the residual fixed. Zero mutes it.

For host sample rate F, use bilinear first-order high-pass and low-pass
sections at 20 Hz and min(20 kHz, 0.45 F). Normalize their combined impulse
energy for unit-variance excitation. For each corner f, form a pole
(1 − tan(π f/F))/(1 + tan(π f/F)). With poles a and b the transfer is

```text
H(z) = sqrt((1 − ab)/2) (1 − z⁻²) / ((1 − a z⁻¹) (1 − b z⁻¹))
```

The spectrum, independence and placement are assumptions. A calibrated
idle recording and the interface floor at the same settings would allow
a better estimate of the broadband level and any discrete spurs.

## Grounding and production changes

Roland [Service Information 100207, October 6, 1983](https://synthfool.com/docs/Roland/Roland_Service_bulletins/Roland_JP-8_100207_10061983_p1.gif)
identifies a ground loop on units through serial 333049. The factory
change starts at 333050. The [component side](https://synthfool.com/docs/Roland/Roland_Service_bulletins/Roland_JP-8_100207_10061983_p2.gif)
and [foil side](https://synthfool.com/docs/Roland/Roland_Service_bulletins/Roland_JP-8_100207_10061983_p3.gif)
show one 100 Ω resistor per two-voice module board, four per instrument.
This replaces an earlier workaround involving the Panel B ground return.
The resistor belongs in the ground loop. R166, the TP6 signal path and
the balanced output termination retain their original values.

In a simple resistive loop driven by a fixed induced voltage, the current
ratio would be Rloop/(Rloop + 100 Ω). The unknown loop impedance and
coupling to audio prevent a prediction of hum at the jacks. The model
leaves hum unspecified. [Panel B restoration photographs](https://jup8restoration.wordpress.com/2017/12/03/jupiter-8-a-different-board-b/)
also show board differences. Check the board and actual component
markings on a reference instrument before fitting parasitic capacitance.

[Roland Service Information 100204, August 1, 1983](https://synthfool.com/docs/Roland/Roland_Service_bulletins/Roland_JP-8_100204_08011983.gif)
corrects the parts list for BA662A selection. The color code concerns
forward voltage and the white dot denotes offset selection. There is no
numerical residual offset here to assign to each voice.

## Per-voice overload before summation

[Sheet 12](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=12)
shows IC29 with 100 kΩ and 15 pF feedback. The [parts list](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=31)
includes TL4558C and µPC4558C. Use the [µPC4558 family data, p. 3](https://www.renesas.com/en/document/dst/upc258-upc4558-datasheet#page=3)
as a proxy, with typical ±14 V swing under light load and 1 V/µs slew.
Actual IC29 limits on a vintage board remain unknown.

The [solver](../../src/amplifier/output/overload.rs) uses loaded TP6
volts x and an IC1 contribution y. Let k = 68/70.2 for R166 and the
summing resistor. With held input current I the target is k × 100 kΩ × I.
At four times host rate, bound the slope of the 1.5 µs response to
±k V/µs and the voltage to ±(14 × k) V. Follow a ramp until the remaining
error reaches 1.5 × k V or the output hits a rail. Use the exact
[two-pole response](../vca/circuit_model.md) for the exponential part.
Hold the rail for any remaining time after crossing. The model assumes
immediate recovery when the drive reverses.

During a ramp of slope s lasting t, including a rail hold with s = 0,
integrate the IC1 feedback pole with τ = 47 kΩ × 22 pF = 1.034 µs.

```text
c = 1 − exp(−t/τ)
Δy = −c y − (47/68) (c x + s (t − τ c))
```

The shared IC1 limits still apply separately to each four-voice sum.
A synthetic 45 µA step from rest gives the following voltages at 3 µs.

| Node | Linear | Slew limited |
| --- | ---: | ---: |
| TP6 | 3.769051 V | 2.905983 V |
| IC1 contribution | −2.067688 V | −1.354308 V |

## Verification

- [Overload tests](../../src/amplifier/output/overload_tests.rs) compare
  both polarities at five rates against midpoint integration of the
  original current equations with 32,768 subdivisions per interval.
  Maximum endpoint difference was 1.074 × 10⁻⁸ V.
- [Noise tests](../../src/output_stage/residual_tests.rs) invert the host
  limiter and gain and discard 4,096 samples before measuring 65,536.
  At 48 kHz the simulated Mix and XLR levels were 1,094.67 and 775.46 µV
  RMS. Maximum deviation from the assumed targets was 0.037 dB across
  8, 44.1, 48, 96, 192 and 384 kHz. This checks numerical agreement with
  the conversion. The original meter uncertainty is unknown.
- Run `cargo test --locked overload_tests -- --nocapture` and
  `cargo test --locked residual_tests -- --nocapture` to repeat.
  All 168 Rust tests passed. RackForge loaded the packaged plugin and
  passed smoke and MIDI clock checks.
- In 96 Wasm comparisons across eight programs, four jacks and three
  sample rates (44.1, 48 and 96 kHz), the 2,560-frame renders matched
  0.18.0 sample for sample after migration with the reference off.
  Enabling the reference changed only Mix and XLR. Restoring v14
  reproduced the enabled renders exactly.
- In paired RackForge runs with eight voices, 1,000 blocks of 128 frames
  at 48 kHz and the reference off, elapsed time divided by audio duration
  was 0.448 for Alloy and 0.443 for Ember. The corresponding 0.18.0
  runs measured 0.450 and 0.441. These averages do not establish
  worst-case block timing.

The next useful captures are simultaneous TP6 and IC1 voltage steps,
loaded output sweeps, harmonic spectra, clipping recovery, channel
leakage and idle spectra with documented ground wiring. Record the unit
revision, exact receiver, bandwidth and meter convention for each run.
