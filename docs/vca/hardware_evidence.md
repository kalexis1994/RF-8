# RF-8 0.10.0 amplifier evidence and measurements

[Original circuit reduction](circuit_model.md) · [Previous results](results.md) · [Controller tests](../../src/amplifier/controller_tests.rs)

## What the search established

No public dataset located in this review ties simultaneous VCA input,
TP7, LM-39 and loaded TP6 readings to a documented Jupiter-8 voice.
Searches included repair reports, scope measurements, calibration,
JP-8 hardware comparisons and component data in English, German and
Japanese. Absolute gain, modulation depth and distortion require
different evidence.

| Evidence | What it constrains | Limit |
| --- | --- | --- |
| [Roland service adjustments 18–19](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=28) | 3 Vpp and minimum gate-induced DC shift | A calibration target alone cannot identify drive or gain curves. |
| [An original JP-8 voice repair](https://jup8restoration.wordpress.com/2018/02/23/roland-jupiter-8-voice-board-repair/) | A faulty voice can be isolated by cycling the voices in test mode. | The report contains no calibrated VCA sweep. |
| [Roland owner's manual, printed p. 20](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=21) | Silence at zero, ENV-2 control and increasing modulation at positions 1–3 | No numerical depth or slider law. |
| [Open Music Labs BA662 tests](https://www.openmusiclabs.com/wiki/BA662/) | Input bias currents around 150 nA and a 10 nA difference on one BA662A | Individual parts with no assignment to a JP-8 voice. |
| [Lithium Grim diode comparison](https://lithiumgrim.jouwweb.nl/blog/645383_magic-diode-comparison) | Forward voltage and current on a discrete 1S2473 | A component sample, with limited low-current precision. |

## DC reference and level

Follow [panel A, sheet 16](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=16),
[JK7 on sheet 19](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=19)
and [the revised controller, sheet 36](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=36).
With both controllers connected, the expression pedal unplugged and
no external CV, R53 pulls the shared line up to +15 V through 39 kΩ.
The jack's normal contact returns through R2 (18 kΩ). AL1-7 and AL2-7
each feed R108 (100 kΩ) and R109 (1 kΩ). Ignore input bias and leakage
in this calculation. The open external CV branch passes no DC.

```text
(15 − Vjack) / 39000 = Vjack / 18000 + 2 × Vjack / 101000
Vjack = 3.80813 V
Vref = Vjack × 1000 / 101000 = 37.7042 mV
```

This replaces the previous 31 mV estimate. All eight simulated voices
were retrimmed from 22.35 to 30.608 kΩ at VR18 to preserve the service
target. The [same TP4 injection](results.md#service-checks) gives
2.99973–3.00038 Vpp at TP6 for two and four poles and host rates
44.1, 48, 96 and 192 kHz. The digits show numerical repeatability.
They do not establish the precision of a physical instrument.

For the transient response, C14 sees the changing incremental emitter
resistance of TR17. Express the capacitor state as the normalized
command x which would maintain its present voltage. With target u,
the [offline table](../../build_support/amplifier_bias.rs) includes
the quiescent current when evaluating emitter resistance. The output
current still subtracts that pedestal for silence.

```text
dx/dt = (u − x) × [1/R91 + 1/R92 + 1/(R212 + VT/I17(x))] / C14
```

The midpoint integration error against a separate capacitor-voltage
solver was below 0.00015 of the IC34 tail current for a 0 → 1 → 0.25
→ 0 sequence across 8, 48 and 96 kHz. At 48 kHz it was below 0.000003.
The last 1e−11 of normalized panel travel snaps to the requested value.

| Travel | Previous normalized level | New normalized level | New ENV-2 gain |
| ---: | ---: | ---: | ---: |
| 0% | 0 | 0 | 0 |
| 25% | 0.27945 | 0.29218 | 0.20627 |
| 50% | 0.55461 | 0.57375 | 0.47003 |
| 75% | 0.79782 | 0.81247 | 0.73483 |
| 100% | 1 | 1 | 1 |

## LFO edges and depth

The controller parts list identifies D15 as 1S2473. Reuse the
[component readings and uncertainty analysis](../vco/hardware_evidence.md#independent-measurement-of-the-diode-type)
at 355.913 and 455.890 mV. Use the log-current slope of these two
points and anchor the exponential minus one at the lower point.
This gives a provisional diode law for the current range of IC13.
The previous clamp at −0.6 V ignored the pre-knee current and
changes in recovery time. With v equal to minus IC13 pin 1,

```text
C97 × dv/dt = Vin/R119 − v/R118 − Is × (exp(v/slope) − 1)
```

[Controller code](../../src/amplifier/control.rs) integrates the
feedback network by bounded RK4 steps of at most 4.63 µs. At ±5 V
drive, IC13 pin 1 settles near −0.394 and +1.538 V. Edge and recovery
errors stayed below 47 µV relative to direct exponential integration
with 512 midpoint steps per sample. This checks numerical accuracy
under the assumed component law.

The late R110 legend is incomplete in the scan. The default remains
330 Ω from [sheet 11](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=11).
The last two rows are sensitivity checks only. Depth is the difference
of the settled high and low plateaus divided by their sum, with full
level and a bipolar square LFO. Off is zero in all cases.

| R110 | Position 1 | Position 2 | Position 3 |
| ---: | ---: | ---: | ---: |
| 330 Ω | 0.76% | 1.78% | 3.50% |
| 680 Ω | 1.59% | 3.86% | 8.05% |
| 1 kΩ | 2.39% | 5.98% | 13.23% |

## Distortion and calibration

The unmeasured nominal IC28 transfer remains symmetric. At 4.5333 Vpp,
1 kHz and full level, simulated H2–H9 THD remains 0.351%. That value
belongs to the model. Output-buffer offsets from component tests do
not belong in IC28's unbuffered current path.

The [voice profile](../../src/amplifier/calibration.rs) accepts
individual bias currents through `from_device`. A 10 nA increase at
pin 2 with pin 3 fixed changes the equivalent offset by 4.7 µV.
Use `from_trims` for an offset that already includes resistor loading.

For new unit data, document the board revision, markings, temperature,
voice ID, input level and load. Capture the following in order.

1. Record the input to R119, IC13 pin 1, IC12 pin 3 and LM-39 separately
   for each controller. Confirm R110. Collect nine settled LM-39 points
   from mute to full at eighth intervals with modulation off. Subtract
   the mute pedestal. Use `AmplifierControllerCalibration::from_tremolo_network`
   and `with_lm39_sweep`, then `Rf8Processor::set_amplifier_controllers`
   in A–D, E–H order. A measured sweep scales the modulation-off voltage
   by the modeled IC12 ratio when modulation is enabled.
2. Null VR17. At fixed LM-39 and TP7 = 10 V, record centered positive
   peaks at the selected input before R160/R161 and at loaded TP6.
   Use two input magnitudes U and 2U, well below clipping. Reject pairs
   too close to the noise floor or the linear limit. For outputs P and Q,
   the double-angle identity gives tanh²(x) = 2P/Q − 1. This identifies
   the differential voltage scale and available current under the
   assumed tanh model. `with_ic28_peaks` applies this fit. The
   [recovery test](../../src/amplifier/calibration_tests.rs) uses
   synthetic 47 mV scale data and checks independent amplitudes.
3. Install the eight profiles via `set_amplifier_calibration`.
   Validate against additional levels, negative peaks, H2, H3 and
   full-bias sweeps. A two-point fit cannot establish device asymmetry,
   slew or the dependence of distortion on temperature.

Run `cargo test --locked amplifier:: -- --nocapture` to reproduce the
numerical tests. Controller and device profiles survive resets and stay
outside state v6. The installed Wasm restored 24 factory and 96 edited
0.9.0 states across 44.1, 48 and 96 kHz, including all four tremolo
positions. The 24 mute checks returned exact zero. Recall compares
repeated renders in the new engine, not audio equality across versions.
