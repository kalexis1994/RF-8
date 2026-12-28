# RF-8 0.12.0 LFO verification

The [0.13.0 investigation](hardware_evidence.md) updates the loaded
controller poles, sample-and-hold edge and auxiliary performance controls.

[Circuit and assumptions](circuit_model.md) · [Numerical checks](../../src/lfo/measurements.rs) · [Transient checks](../../src/lfo/transient_tests.rs) · [Processor checks](../../src/lfo/processor_tests.rs)

See the [Legowelt pulse and vibrato comparison](pwm_calibration.md)
for output measurements with continuous and scanned controls and the
[0.22.0 results](../controller/modulation_depth.md) for the revised PWM and vibrato paths.

## Nominal and service settings

[Roland's specification](https://support.roland.com/hc/en-us/articles/201945109-JUPITER-8-Technical-Specifications)
lists 0.05–40 Hz and a delay of 0–4 s.
[Adjustment 21](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=29)
sets VR3 for three cycles at 10 ms/div. Assuming ten horizontal divisions,
the high setting gives 30 Hz. Scope width is an assumption. RF-8 ships
with the published 40 Hz endpoint and offers a separate native fit.

```rust
use rf8::{LfoCalibration, Rf8Processor};

let mut instrument = Rf8Processor::default();
instrument.set_lfo_calibration(LfoCalibration::service_reference());
```

Use `LfoCalibration::from_trims(max_rate_hz, saw_trim_ohms, delay_seconds)`
for a measured controller. Use `with_timing_capacitance_nf` to vary C8
at fixed bias. A measured maximum rate already includes capacitor error.
Profiles survive host reset, all-sound-off and preset recall. They are
independent of the patch. The distributed Wasm uses nominal calibration.

## Model outputs

The following readings come from simulation after the common gain stage,
at 48 kHz with 5 Hz rate, zero delay and one cycle of settling. Voltages
are referred to LM-26 using the assumed 5 V reference peak. The schematic
marks 10 Vpp at the earlier send, so matching the square by construction
does not verify the absolute level of the other taps.

| Wave | Minimum V | Maximum V | Peak to peak V | Mean V |
| --- | ---: | ---: | ---: | ---: |
| Sine | −5.3782 | 5.3782 | 10.7564 | 0.0000 |
| Descending ramp | −5.2048 | 5.3870 | 10.5918 | −0.0112 |
| Square | −5.0000 | 5.0000 | 10.0000 | 0.0000 |

The nominal sine and ramp retain their different amplitudes. A scope
comparison should capture both the send and the return to separate
waveform conversion from IC16 gain. A sample-and-hold peak depends on
the sampled noise and the duration of the observation.

At maximum delay the reduced IC17 path gives a fitted bias of 0.1811 µA.
The gain below is relative to the continuous signal, sampled with the
same LFO phase. Only the approximate onset is constrained by §21.

| Time after first gate | 0 s | 4 s | 5 s | 6 s | 7 s | 8 s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Relative gain | 0 | 0.0135 | 0.3562 | 0.7009 | 1 | 1 |

## Repeatable checks

Run `cargo test --locked lfo:: -- --nocapture`.

- §21 checks the timing of each comparator transition within one sample
  over three periods. Cases cover a 20 s period, noninteger sample counts,
  the nominal and service settings, and an alternative 58.75 nF capacitor.
  The TP5 step changes sign across the VR2 range and vanishes at the
  computed trim. The sine table leaves less than 1 nA current imbalance
  across 10,000 points under the assumed diode model.
- Independently integrate the reduced delay equation at 2048 steps/s,
  then solve the TR23 load line by current bisection. The maximum absolute
  gain difference from the interpolated table was 0.000387. Agreement
  here tests numerical implementation only.
- §22 checks the full square plateaus at ±12 semitones and the separate
  CC1 contribution. §23 uses the [existing filter fit](../vcf/results.md).
  Integration tests isolate the four modulation destinations, hold a chord
  with the pedal, switch taps mid-cycle and confirm that the inactive
  random tap still samples. A split at frame 909 reproduces a single
  render with simultaneous automation and MIDI.
- The Wasm comparison read 0.11.0 states for all eight programs at
  44.1, 48 and 96 kHz. Version 8 preserves the 208-byte parameter payload
  of v7 and appends zero seconds at index 52. With the new control edited,
  recall reproduced all 72 blocks of 128 samples exactly at each rate.
  Waveform and noise changes can affect how a prior patch sounds.

## Hardware measurements still needed

1. Record serial, controller revision, C8, temperature, panel position
   and measured rate. Capture TP5, the comparator output and AL-8 together
   at slow, middle and maximum rates. Include the horizontal timebase.
2. Compare positive and negative peaks and the midpoint discontinuity.
   Record AL-9 and LM-26 to separate the panel return and delayed gain
   from the shaper. Repeat with both pulse and sine.
3. Capture controller TP8 and LM-26 at several delays. Measure onset,
   10%, 50% and 90% gain with a held note, repeated staccato notes,
   overlapping notes and a pedal hold. Record the trigger line alongside.
4. Compare IC4, the TR7 gate and C4 against the random output with both
   VCO-2 ranges. Measure hold droop, acquisition interval and correlation.
   Reserve different rates for validation.
5. Measure VCO high and low frequency, PWM duty, VCF modulation ratio
   and VCA level at the same phase. Separate panel depth from any bender
   contribution. Repeat with upper and lower controllers before extending
   the model to independent parts.
