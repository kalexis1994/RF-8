# Scanned vibrato and pulse width in RF-8 0.22.0

[0.21.0 measurements](../lfo/pwm_calibration.md) · [Controller](circuit_model.md) · [Legowelt sources](../legowelt_screening.md) · [Regression tests](../../src/module_controller/depth_tests.rs)

The [0.22.1 service check](service_sweep.md) corrects the oscillator range
used for §11. The results below are the historical 0.22.0 baseline.

Both scanned modes now use voltage-dependent bias current and one-sided
LFO PWM. Direct retains the previous bipolar path. Stored controls and
the v15 state layout are unchanged. Recalling scanned states can sound
different. The factory translator now uses the same depth curve for
manual panel positions as for LFO and ENV-1 positions.

## From the 8-bit word to current

The revised [controller drawing, sheet 36](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=36)
places the C39 and C41 holds before R116/C17 and R114/C22 respectively.
Retain the 5/256 V ladder and the optional measured bit corrections.
Smooth voltage through the nominal 10 ms poles before looking up the
current. Preserve the voltage on a source change. The PWM switch changes
the source driving IC20A while the level capacitor stays in circuit.

| Path | Effective DC resistance | Endpoint |
| --- | --- | --- |
| TR21 to IC14 | R116 10 kΩ + centered VR6 5 kΩ | ±12 semitones with the reference square, [§22](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=29) |
| TR14A to IC20A | R114A 22 kΩ + centered VR12A 5 kΩ + four loads through common R114 1 kΩ | 30 µs space at C2 in manual mode, [§11](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=26) |

At build time solve the existing junction model at each code. Use
I = (V − Vbe) / R and I = 100 µA exp((Vbe − 0.600 V) / 25.69 mV).
Normalize each curve at code 255. The four PWM branches are assumed
identical. Physical trim positions, temperature and transistor matching
are unknown. The dynamic poles still use the unloaded RC approximation.

[Current tables](../../build_support/modulation_depth.rs) are interpolated
at fractional held voltages. The [control mapping](../../src/module_controller/modulation_depth.rs)
selects the nearest current for semitone and manual duty targets. LFO and
ENV-1 depth take slider position, rounded to the nearest code before
conversion. RF-8 preserves the host extension above 50% for manual duty.
The older code-13 subtraction for vibrato is retired. The Encore limits
describe a recommended digital range, insufficient to define a hard
analog cutoff. This is a circuit estimate. A measured TP2 sweep and
IC14 output at known codes would distinguish ladder errors from bias gain.

## Width at increasing depth

On [module sheet 12](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=12)
LM-26 enters through R116 (15 kΩ) with +10 V through R126 (30 kΩ).
The unloaded mix is (2 × LM-26 + 10 V) / 3. Even when delay suppresses
the AC signal, the DC term remains. This explains a changing center
consistent with the owner's manual, printed page 17.

Let S = 0.5 − 30 µs × 442 Hz × 2^(−9/12), g be normalized TR14A current,
b be the host width (0.5 for the stock modulated patches), and u be
the existing normalized shared LFO. Apply the service clamp after mixing.

```text
LFO duty   = b − S × g × clamp(1 + 0.89 × u, 0, 2) / 2
ENV-1 duty = b − S × g × envelope
```

Long 3 has center 0.29794 and half swing 0.19257. Dividing the observed
swing/offset ratio by the RF-8 sine fundamental (about 1.071) gives
0.89023. Round to 0.89 for the effective AC factor. This lumps the
return level, loading, OTA transfer and possible comparator offset
together. It assumes a 50% starting point. Only about one cycle is
observed. Other LFO shapes share the model and still need measurements.

| PWM code | Current fraction | Minimum duty (%) | Maximum duty (%) |
| ---: | ---: | ---: | ---: |
| 0 | 0 | 49.998 | 50.030 |
| 64 | 0.15753 | 42.421 | 49.836 |
| 128 | 0.43746 | 28.950 | 49.541 |
| 191 | 0.71603 | 15.546 | 49.249 |
| 255 | 1 | 2.358 | 48.952 |

These are measured extrema from RF-8 renders at the slow sine setting.
They include edge detection error. The hardware panel positions are
unknown. Code 215, inferred from center alone, gives 29.785% center
and 19.288 points of fitted swing versus 29.794% and 19.257 on Long 3.
The AC gain uses the same recording. This is an in-sample comparison.

Three independent static targets also fall within the available range.
Measure median duty from 50–600 ms of Synth Short PWM less res 1–3 and
render MIDI 60 with the nearest manual setting. Each target is fitted
separately. These clips cannot verify the slider taper or source switch.

| Take | Observed (%) | Equivalent RF-8 code | RF-8 (%) |
| --- | ---: | ---: | ---: |
| 1 | 13.4387 | 197 | 13.5312 |
| 2 | 29.5655 | 123 | 29.6020 |
| 3 | 49.0211 | 30 | 49.1065 |

## Repeated vibrato check

Fit on Long 1 only. The scanned ENV-1 recovery uses code 221 and the
existing envelope service timing. Vibrato selects code 29. The second
recording is reserved for checking the repeat.

| Signal | Rate (Hz) | Peak (cents) | Width curve error against Long 2 (points RMS) |
| --- | ---: | ---: | ---: |
| Long 2 | 6.02137 | 14.522 | — |
| Scanned 0.21.0 | 6.05849 | 16.007 | 0.285 |
| Scanned 0.22.0 | 6.05849 | 15.581 | 0.283 |
| Scanned 0.22.0 with local fit | 6.02220 | 14.478 | 0.283 |

The optional native profile uses two piecewise linear segments in
normalized current, joining mute, the intermediate anchor and full scale.
The bench infers a square-equivalent 0.134528 semitones at modeled code
29 by dividing out RF-8's sine response. Code 183 quantizes the rate to
6.05849 Hz. Correct its speed by the observed ratio through the existing
timing profile. The equivalent C8 value is a software adjustment.
Neither the code nor capacitance is known for the recorded instrument.
The package keeps nominal settings. Applying a local correction to
every controller would need more labeled rates and depths.

```rust
use rf8::{LfoCalibration, Rf8Processor, ScanCalibration};

let mut synth = Rf8Processor::default();
let controller = ScanCalibration::module().with_vibrato_anchor(29, 0.134528).unwrap();
synth.set_scan_calibration([controller; 2], ScanCalibration::pitch());
synth.set_lfo_calibration(LfoCalibration::default()
    .with_timing_capacitance_nf(47. * 1.006027).unwrap());
```

## Repeat the comparison

Use the three Synth PWM long files described in the [original procedure](../lfo/pwm_calibration.md).
Include the three optional Synth Short PWM less res files in the same
directory for static checks. The CSV destination must be new.

```sh
cargo test --locked --lib depth_tests
cargo run --release --locked --example calibrate_pwm -- local/references/Legowelt_JP8 local/pwm-022.csv
```
