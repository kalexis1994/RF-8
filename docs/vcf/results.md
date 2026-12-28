# Filter experiment 001 • RF-8 0.6.0

[Plan](experiment_plan.md) · [Circuit](circuit_model.md) · [Workshop tests](../../src/filter/service_tests.rs)

The [0.7.0 follow-up](hardware_evidence.md) compares early and late
service settings and examines the available hardware measurements.

These are **simulations**. No JP-8 was recorded for this experiment.
Values fitted to service drawings check internal consistency. The
independent solvers measure numerical accuracy for the chosen equations.

## Control path

Use the late settings in [service notes p. 27, adjustments 13–17](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=27).
The [controller](../../src/filter/controls.rs) smooths the cutoff, resonance,
envelope amount, HPF and tracking levels using a nominal 10 ms time constant.
The [revised controller, p. 36](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=36)
shows 1 kΩ and 10 µF on several destinations including R115/C16 and
R149/C25, and 10 kΩ with 1 µF at R131/C19. These are unloaded estimates.
Exact panel tapers, DAC codes, multiplexer timing and droop are unknown.
The initial patch sets the initial voltages. Modulating waveforms enter
after panel smoothing.

| Adjustment | Interpretation | RF-8 result |
| --- | --- | --- |
| 13, VR16 | One cycle at C2 and four at C4 | Unity tracking gives a 4× control ratio over two octaves. |
| 14, VR19 | One cycle in 20 ms, then five in 200 µs at the same auxiliary bias | 50 Hz to 25 kHz, a 500× span. |
| 15, VR21 | One cycle in 2 ms, then 16 in 0.5 ms | 500 Hz to 32 kHz implies 64× or six octaves. |
| 16, VR20 | Tune to A442 at panel position 4 with modulation off | 442 Hz nominal frequency request. |
| 17, VR14 | Decaying pulse response with excursions labeled 8 and 2 | Fit an effective maximum feedback of 3.83 to the 0.25 ratio at high simulation rate. |

The width calculation assumes ten horizontal divisions. The 50 Hz lower
setting includes envelope bias. Combining the span with the independent
tuning point gives 36.799–18399.426 Hz for the unmodulated pole request,
with a normalized auxiliary envelope value of 0.07371 for the width test.
A four-pole cascade attenuates by about 12 dB at the individual pole
frequency. A quoted filter cutoff may instead describe an overall −3 dB
point or a resonant peak. [Sound On Sound](https://www.soundonsound.com/reviews/arturia-jupiter-8v)
reports different maxima on two original units. One universal measured
slider curve cannot be inferred from that comparison.

```text
f = 442 × 2^octaves
octaves = log2(500) × (cutoff − 0.4)
        + tracking × (MIDI key − 60) / 12
        + 6 × signed envelope depth × selected contour
        + 2.49 × LFO depth × bipolar LFO
```

[Roland's specifications](https://support.roland.com/hc/en-us/articles/201945109-JUPITER-8-Technical-Specifications)
give 0–120% tracking. Use middle C as pivot per the
[owner's manual](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=20).
The service diagram marks unity around 7.5 on the physical slider.
RF-8 stores the tracking ratio directly. Its signed envelope control
remains available for either envelope for patch compatibility.

[Adjustment 23, p. 29](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=29)
shows a half-height waveform. Interpret this as a 0.5 ratio of low to
high output swing. Simulate a 10 Vpp square at late C4, 2′, A442,
12 dB tap, full cutoff, zero resonance, and the two LFO plateaus.
At high simulation rate the old ±3 octave assumption gives 0.29527.
Fitting ±2.49 octaves gives 0.50027. This uses settled amplitudes before
decimation. A different reading of the drawing, bandwidth or oscillator
level could change that fit.

## Bench trim and production decay

At a trial loop gain of 4.1 the untrimmed nonlinear oscillator settles
at 435.757 and 1727.620 Hz for requests of 442 and 1768 Hz. Fitting
+24.6 cents of tuning and a tracking scale of 1.00657 gives 441.920 and
1768.266 Hz at a 192 kHz internal rate, within 0.32 cent of both targets.
The test starts the loop with a single pulse and measures crossings over
the last half second of a two-second run. These trim values belong to
that experiment. The shipped profile uses unity scales and a maximum
gain of 3.83. The same stimulus decays below 1 mV in the production test.

For adjustment 17, use late E3 at 8′, square wave, a centered 10 Vpp
input, the 12 dB tap and maximum cutoff. Compare the last complete
excursion to the first in one positive half-cycle after 40 half-cycles.
Half-periods are rounded to host frames. The service drawing lacks
calibrated axes, so 0.25 is an approximate target.

| Host rate | Simulated excursion ratio |
| ---: | ---: |
| 44.1 kHz | 0.27761 |
| 48 kHz | 0.27325 |
| 96 kHz | 0.26865 |
| 192 kHz | 0.25268 |
| 384 kHz | 0.25172 |

Without the extra subdivision the 48 kHz result was 0.28840. Finite
sampling of peaks, time warping and the number of complete extrema
affect the ratio. The [0.8.0 controller model](control_curves.md) supersedes the linear resonance mapping.

## Independent checks

Run `cargo test --locked filter:: -- --nocapture`.

- [Complex transfer](../../src/filter/response_tests.rs) uses the analog
  impedances, including the compensation and return paths. Twelve cases
  at 48 kHz cover both taps, four test frequencies from 100 Hz to 4 kHz,
  various HPF settings and gains up to 3.7. Worst magnitude difference
  was 0.04381 dB and worst phase difference was 0.08104°. At 4 kHz
  with a 1 kHz pole, HPF bypassed and resonance zero, the two outputs
  measured −24.595 and −49.226 dB.
- [Continuous-time integration](../../src/filter/nonlinear_reference.rs)
  uses classical RK4 with exact tanh, nine states and 16 then 32 slices
  per substep. Apply ±5 V edges, 390 Hz HPF, feedback 3.65, switch
  taps and step cutoff from 1250 to 2500 Hz. Peak errors at the selected
  coupling output were 7.387, 4.339, 0.568 and 0.077 mV at 44.1, 48,
  96 and 192 kHz. Doubling resolution changed the reference peak-error
  estimate by less than 0.1 µV.
- All 47 tests passed, including invalid profile inputs, extremes from
  8 to 384 kHz, panel settling, state recall and block splits. On the
  local machine RackForge processed eight voices with 128-frame blocks
  for 1000 blocks at real-time ratios 0.550 (Ember) and 0.487 (Alloy).
  These are throughput observations. Host load and patch affect timing.
- The installed Wasm passed the host smoke and MIDI clock tests. Each
  of the eight saved 0.5.0 factory states restored all 184 bytes. For
  the same MIDI input the restored state and current preset rendered
  identical audio in 0.6.0. All eight differed from their 0.5.0 audio.

## Replacing estimates with measurements

The [native interface](../../src/filter/calibration.rs) accepts individual
profiles. Calibration belongs to the physical voice and survives note
reassignment, reset and patch recall. The Wasm panel retains 45 controls.

```rust
use rf8::{FilterCalibration, Rf8Processor};

let mut instrument = Rf8Processor::default();
let mut profiles = [FilterCalibration::default(); 8];
// Example only. Voice A, nominal C45 and four pole capacitors in signal order.
profiles[0] = FilterCalibration::from_service_trims(0., 1., 3.83)
    .unwrap()
    .with_capacitances_pf(680., [240., 240., 240., 240.])
    .unwrap();
instrument.set_filter_calibration(profiles);
```

A useful capture set identifies the serial number, module revision, voice,
temperature, tuning state and scope loading. Record TP4, the HPF output,
TP5, IC27 pin 15 and TP6 with the same input. Sweep level and frequency
at both slopes and several resonance positions. Keep both the steady
response and the step decay. Record the control voltages during the
slider sweep. These traces would separate the unknown BA662 drive and
panel tapers from IR3109 compression and downstream VCA loading.
