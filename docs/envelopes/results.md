# RF-8 0.11.0 envelope predictions and verification

[Circuit assumptions](circuit_model.md) · [Numerical tests](../../src/envelope/measurements.rs) · [Processor tests](../../src/envelope/processor_tests.rs)

## Predicted response

These are nominal model outputs before the filter and amplifier. The
[Roland specification](https://support.roland.com/hc/en-us/articles/201945109-JUPITER-8-Technical-Specifications)
gives the two end settings. Intermediate values are predictions from the
loaded slider and assumed time conversion with key follow off.

| Travel | Attack to 10 V, ms | Decay or release to 1% error, ms |
| ---: | ---: | ---: |
| 0% | 1.00 | 1.00 |
| 25% | 51.98 | 71.70 |
| 50% | 310.22 | 494.82 |
| 75% | 1091.28 | 1928.28 |
| 100% | 5000.00 | 10000.00 |

From zero, the predicted 10%, 50% and 90% crossings occur at 6.28%,
36.91% and 83.40% of the attack period. With 2.5 V sustain the output
is 2.575 V one decay time after the peak. Release at that point leaves
25.75 mV after one release time. The BA662 path downstream has its own
[nonlinear response](../vca/circuit_model.md). Audio level near silence
is a poor proxy for the voltage left on the timing capacitor.

With tracking enabled the provisional MOD model gives the following
ratios for attack, decay and release. These ratios are independent of
the panel time settings by construction.

| MIDI note | Threshold, V | Effective speed | Time on / time off |
| ---: | ---: | ---: | ---: |
| 36 | 3.530 | 0.3231 | 3.095 |
| 48 | 4.205 | 0.4038 | 2.476 |
| 60 | 4.880 | 0.4940 | 2.024 |
| 72 | 5.554 | 0.5960 | 1.678 |
| 84 | 6.229 | 0.7136 | 1.401 |
| 96 | 6.904 | 0.8524 | 1.173 |

## Verification

Run `cargo test --locked envelope::` to repeat the Rust checks.

- Compare the fastest rise, peak crossing and decay with the continuous
  solution at 8, 44.1, 48, 96 and 384 kHz. A 1 ms attack at 44.1 kHz
  crosses after 44.1 samples. The next output includes 0.9 sample of decay.
- At 8 kHz test the long settings with nominal components, the service
  multiplier and an 85 nF example. The test covers both 5 s and 6 s
  attacks, the subsequent decay and release. It also checks a partially
  discharged retrigger and the sustain controller's 10 ms pole separately.
- For all 61 keys count comparator decisions on a 16,384-point ramp and
  integrate the enabled intervals. Compare the averaged implementation at
  200 kHz after each of 28 complete 35 µs cycles on a minimum attack.
  The discrepancy stays below 0.5 mV at these boundaries. This comparison
  checks the averaging calculation under the assumed MOD law. It cannot
  establish actual chip behavior or instantaneous ripple.
- Exercise polarity separately with pitch, PWM and both VCF sources.
  Verify independent charge after a voice falls silent, allocation across
  all eight voices, simultaneous switch automation and a ninth note at a
  block boundary. Check atomic rejection of malformed state.

Version 7 appends polarity and the two tracking switches at indices
49–51. Older patches retain the original values and get three zeros.
The 0.10.0 and 0.11.0 Wasm builds were tested with all eight presets at
44.1, 48 and 96 kHz. Reading a 200-byte v6 patch preserved the 196-byte
parameter payload in the 212-byte v7 state. After switching all three
controls on, v7 recall reproduced 72 blocks of 128 samples exactly.
This checks recall within 0.11.0. The new envelope shapes can change the
sound of an older project.

## Calibration against a reference instrument

[Service adjustment 20](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=28)
uses voice H, VR22 for ENV-1 and VR23 for ENV-2. Its 6 s reference
differs from the published 5 s maximum. The follow-up comparison around
panel 4–5 uses an adjustable timebase. It does not specify a calibrated
midpoint. Keep the factory position and the measured timing together.

```rust
use rf8::{EnvelopeCalibration, Rf8Processor};

let mut instrument = Rf8Processor::default();
let mut profiles = [[EnvelopeCalibration::default(); 2]; 8];
// Compare both generators on H to the nominal A–G voices.
profiles[7] = [EnvelopeCalibration::service_reference(); 2];
instrument.set_envelope_calibration(profiles);
```

1. Record board revision, warm-up, assignment order, physical voice,
   gate, trigger and the TP8 or TP7 voltage. Use positive polarity and
   tracking off. Capture a fully discharged start and a steady plateau.
   Compare peak height, time to peak and fractional crossings. A systematic
   curvature error is a reason to revisit the assumed rail.
2. Capture A, D and R at each quarter of slider travel. Use more than
   one sustain value. For decay subtract the final plateau before measuring
   the residual. Fit the time law on a reference voice with
   `EnvelopeTiming::from_seconds` and `Rf8Processor::set_envelope_timing`.
   Hold back intermediate positions for validation.
3. For each of the sixteen generators compare all three durations with
   the reference. Fit a shared multiplier only if the three ratios agree.
   Use `from_components` for capacitance and effective trim. A time
   measurement alone identifies their product. Avoid applying the 6/5
   factor again if it is already in the measured table.
4. Compare tracking off and on at six successive Cs. Record the ramp
   and pin 1 duty alongside the envelope. Test whether time ratios agree
   across A, D and R before calling `with_key_follow_rates` with off/on
   ratios. Reserve notes between Cs for verification.
5. Release during the rise and again during decay. Retrigger the same
   physical voice at several remaining voltages. Compare the first voltage
   after the trigger and remaining time to peak. Check voice identity
   before interpreting an apparent return to zero.

Profiles belong to the instrument and survive program loads, host reset
and all-sound-off. The native API accepts measured values. The distributed
Wasm uses nominal values for all sixteen chips. No artificial voice scatter
or thermal coefficients were added without evidence.
