# RF-8 0.13.0 LFO evidence and auxiliary modulation

[Main circuit](circuit_model.md) · [Pad implementation](../../src/lfo/pad.rs) · [Pad checks](../../src/lfo/pad_tests.rs) · [Controller and sampling checks](../../src/lfo/capture_tests.rs)

## Evidence from an original unit

In his [Sound On Sound comparison](https://www.soundonsound.com/reviews/arturia-jupiter-8v),
Gordon Reid reports a maximum upward excursion of ten semitones and a
downward excursion of nine on his own Jupiter-8, specifically from the
performance panel. That identifies two endpoints. The report gives no
scope trace, board revision, waveform, tuning procedure or uncertainty.
The neighboring pitch-bend observation is about the lever, a different
control. Keep the programmed vibrato at its [§22 service setting](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=29).

The original [owner's manual, printed p. 14](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=15)
identifies a separate touch pad, rise control and independently switchable
pitch and filter depths. The [bender schematic, sheet 18](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=18)
shows the auxiliary path. Follow AN-8 through [Panel A](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=16)
and the [revised controller](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=36).
The source is the selected LFO waveform before the programmable IC16
delay gain. The two pitch inputs sum independently of the VCO modulator
destination switch. The VCF input joins the cutoff summer downstream
of the programmable IC15 modulation. The pad leaves PWM and VCA depth alone.

Hardware reviews, service documents, repair discussions and public
emulation projects did not yield a calibrated set of AL-8, AL-9, LM-26
and controller TP8 traces. The [Audiofanzine hardware review](https://fr.audiofanzine.com/synthe-analogique/roland/jupiter-8/editorial/tests/les-classiques-roland-jupiter-8.html)
lists the familiar rate and delay ranges. It supplies no waveform or
onset measurements to distinguish a particular unit's settings.
[Roland's specification](https://support.roland.com/hc/en-us/articles/201945109-JUPITER-8-Technical-Specifications)
remains the basis for the nominal range.

## Auxiliary path in Whole mode

At rest TR7 keeps C5 charged. Closing SW7 allows C5 to discharge through
R35 and VR4. Approximate switch resistances and base currents by zero
and use a 15 V rail. Represent VR4 by its contribution to the RC time in
seconds. Its actual audio taper is unknown. The fastest setting retains
the fixed 3.3 kΩ resistance. For release use the 100 Ω R36 path.

```text
rise time constant    = (3.3 kΩ + 0…500 kΩ) × 2.2 µF = 7.26…1107.26 ms
release time constant = 100 Ω × 2.2 µF = 0.22 ms
I                     = max(0, 15 V − V(C5) − 1.2 V) / 100 kΩ
IC5 output            = 100 kΩ × I × tanh(V(AN-8) / (331 × 2 kT/q))
```

Use 0.6 V per forward junction, balanced TR2 collectors, R4/R15 for
the input attenuation and R18 for differential conversion. The sign
reverses relative to the oscillator representation because AN-8 precedes
IC16. For pitch, R38 and the buffered 50 kΩ VR7 track give up to 50/51
of the output. Use 47/(220 + 1) for the subsequent summer. For cutoff,
R11 loads the lower segment of VR8 with 47 kΩ. The 1 kΩ feed, inverting
stage and 100 kΩ return give a nonlinear depth curve. Use the existing
filter width per 5 V and per-voice calibration for the resulting voltage.
The VCF swing remains a prediction.

| Full pitch depth with a settled ±5 V square | Lower semitones | Upper semitones |
| --- | ---: | ---: |
| Circuit estimate | −9.87 | +9.87 |
| Reid JP-8 profile | −9.00 | +10.00 |

The optional second row uses a 9.5-semitone half-span and a +0.5-semitone
center scaled by pad level. The fit assumes a square-wave reference for
reproducibility. A center error, unequal waveform peaks and trim errors
cannot be distinguished from the report. Do not transfer that correction
to other units, other destinations or the programmed delay. The default
uses the first row. Different waveform amplitudes can give different extrema.

RF-8 maps SW7 to MIDI CC80 at 64 or above, plus a persistent Pad Hold
switch in the patch. Their logical OR drives C5. A depth of zero disables
the corresponding destination. CC1 preserves the previous vibrato path.
These are host conventions. The historical instrument uses a physical pad.

## Rate and delay controller loading

The independent [VSX-8 service analysis and corrections D-067/D-070](https://github.com/wiz4rd-de/VSX-8/blob/8d365f9867161323965a9a45bceffa053c33a126/DECISIONS.md)
prompted a recheck of the load seen by C9. The 0.12.0 model used the
series resistors alone. Sheet 36 puts a 560 Ω temperature-dependent
resistor at each converter input. At nominal resistance with centered
100 kΩ trims, the trim branches have 25 kΩ source resistance. Neglect
transistor input current for this small-signal estimate.

| Node | Parallel branches in Ω | Time constant at 0.47 µF |
| --- | --- | ---: |
| C9 rate | 15000, 560, 27000, 220000 + 25000 | 248.22 µs |
| C21 delay | 11000, 560, 470000 + 25000 | 250.18 µs |

These times describe edits to held control voltages. The four-second
onset endpoint is unchanged. Absolute slider calibration and the mapping
from delay voltage to timing current are still approximate.

## Random waveform

TR6 has an emitter at −15 V and an R40 return to ground. With a 0.6 V
forward drop its base sits near −14.4 V. The negative comparator step
turns TR6 off so R35 can release the gate of TR7. Approximate cutoff
duration by discharging C7 through both R41 and R40, starting from the
settled base clamp.

```text
B = (14.4 + 2 × 13.465) × 1 MΩ / 1.56 MΩ
aperture = 470 pF × 1.56 MΩ × ln(B / 14.4) ≈ 447 µs
```

This replaces the single R41 × C7 estimate on the opposite edge. It
assumes ideal junction clamping and ignores reverse conduction, storage
and gate capacitance. The assumed 150 Ω switch gives a 10.2 µs acquisition
time with C4. The [2SK117 data sheet](https://static.datasheets.com/doc/20524936-toshiba-2sk117-gr1-f--ds.pdf#page=1)
gives a gate current limit at −30 V. That value cannot establish net C4
leakage at the actual operating point. Leave droop at zero by default.
The native `LfoCalibration::with_sample_hold` accepts measured aperture
in µs, effective switch resistance in Ω and signed net leakage in pA.
Leakage is integrated only during hold. A synthetic 68 pA input gives
1 mV/s on 68 nF.

## Validation boundary

Run `cargo test --locked lfo::`. Tests check RC settling, the falling
edge and fractional capture across five sample rates, an artificial
leakage case, C5 response, two pitch profiles, MIDI block splits and
migration. These exercise the implementation. To validate against a
physical unit, record upper and lower AL-8/AL-9, C5, controller TP8,
LM-20, LM-26, LM-41 and TR7 gate/C4 with board revision and patch settings.
Repeat the same note with separate pad and program depths, legato and
staccato attacks, then sweep VR4. Preserve the raw time and voltage scales.
The real gate retrigger policy, delay fade, waveform peaks, random aperture
and leakage remain open.
