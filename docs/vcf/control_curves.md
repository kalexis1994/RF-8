# RF-8 0.8.0 filter controls and distortion

[Previous measurements](hardware_evidence.md) · [Audio circuit](circuit_model.md) · [Rust filter](../../src/filter.rs)

The following results are simulations. We have no calibrated panel sweep,
IR3109 harmonic spectrum or set of eight matched traces from an original
JP-8. The two service trims still use the earlier fits to the TP6 drawings.

**Revision in 0.20.0.** The derivation below describes Direct.
Tracing LM-31 gives R158/C35 for the HPF and R131/C19 for VCF LFO
depth. Both [scanned controller modes](../controller/circuit_model.md)
use the revised HPF branch load and time constant.

## From panel position to current

Follow VR1 and VR3 on [panel D, page 21](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=21),
the [module controller, page 36](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=36)
and the [voice module, page 12](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=12).
The [build script](../../build_support/filter_bias.rs) solves TR18 and TR17
at 257 evenly spaced positions. The audio thread interpolates the two
currents after smoothing the panel positions.

Assume a linear 0–5 V command U, 25 °C, unity common-base current gain
and a base-emitter drop V of 600 mV at 100 µA. This is an illustrative
transistor operating point. The exact DAC span, firmware mapping, PNP
parameters and BA662 bias mirror ratios still need measurements. The
calculation assumes normal operation with service switching inactive.

```text
VT = kT/q
I(V) = 100 µA × exp((V − 0.6 V) / VT)
TR18    I(V) = (U − V) / (22 kΩ + 4 × 10 kΩ) + (15 V − V) / 1 MΩ
TR17    I(V) = (U − V) / (15 kΩ + 5 kΩ)
```

- IC24 drives C19 through R131. Model four identical R140 branches
  sharing the controller. R132 supplies the extra bias. The local
  time constant uses 1 µF × (10 kΩ parallel to 22 kΩ / 4), about
  3.55 ms. This neglects the changing emitter resistance and cross-loading
  from unequal voices. Subtract the modeled rest current to anchor bypass
  at zero as described in the [owner's manual](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=19).
  With unity current transfer, divide the incremental bias by
  2π × 680 pF × 2VT × (150470 / 470) to get the small-signal corner.
  The former 3 kHz estimate is retired. The new span is sensitive to
  controller loading and to the assumed current gain.
- IC21 buffers the resonance command after R124 and C18, retaining
  the 10 ms time constant. Approximate VR14 by its midpoint in series
  with R131A. Use TR17 current divided by its full-scale value, then
  apply the Early or Late loop trim. This separates the knee from
  the gain calibration. Feedback is a loop coefficient, distinct from Q
  or a peak in dB. The audio return still goes through nonlinear IC25.

| Travel | HPF Hz | Feedback fraction | Late gain | Early gain |
| ---: | ---: | ---: | ---: | ---: |
| 0% | bypass | 0 | 0 | 0 |
| 12.5% | 137.39 | 0.02319 | 0.0888 | 0.0812 |
| 25% | 277.75 | 0.15475 | 0.5927 | 0.5416 |
| 37.5% | 419.10 | 0.29369 | 1.1248 | 1.0279 |
| 50% | 560.97 | 0.43410 | 1.6626 | 1.5194 |
| 62.5% | 703.15 | 0.57515 | 2.2028 | 2.0130 |
| 75% | 845.53 | 0.71656 | 2.7444 | 2.5080 |
| 87.5% | 988.05 | 0.85820 | 3.2869 | 3.0037 |
| 100% | 1130.69 | 1 | 3.8300 | 3.5000 |

The [corner test](../../src/filter/control_tests.rs) uses a 1 mV peak
sine at each of five calculated frequencies. The isolated HPF gives
−3.0104 to −3.0117 dB. At a 1 kHz pole with 1 kHz input, HPF open,
Late calibration and four poles, the modeled small-signal gains at
0, 25, 50, 75 and 100% resonance are −12.02, −10.00, −5.69, +0.67
and +19.20 dB. The [complex response test](../../src/filter/response_tests.rs)
checks both taps and trims against the continuous circuit within 0.04 dB.
These checks verify the solver given the chosen bias model.

## IR3109 spectrum

Each stage has its own saturation voltage S and signed imbalance a.
With differential drive x in units of S, set t = tanh(x). The voltage
equivalent of the incremental current is S × t / (1 + a × t). This
follows from translating tanh by atanh(a), subtracting the quiescent
current and normalizing the slope at zero. Its derivative with respect
to the drive in volts is (1 − t²) / (1 + a × t)². The feedback solver
uses that derivative for each stage and checks all four corrections
before deciding on a second Newton step. The default remains symmetric.

The [harmonic test](../../src/filter/distortion_tests.rs) drives R145
with a coherent 1 kHz sine at a 1 kHz pole frequency. It excludes both
BA662s, output couplers, VCA and decimator. Measure the last of 16 cycles
at 192 kHz. THD is the root sum of squared H2 through H9 amplitudes
divided by H1. It agrees with the 768 kHz run within 0.5% relative.

| Input | Two poles | Four poles |
| ---: | ---: | ---: |
| 1 Vpp | 0.001361% | 0.000280% |
| 5 Vpp | 0.033919% | 0.006963% |
| 10 Vpp | 0.134458% | 0.027247% |

A first-stage imbalance of +0.01 at 10 Vpp gives H2 at −68.83 dBc and
−76.85 dBc respectively. This is a sensitivity test. [Open Music Labs](https://www.openmusiclabs.com/wiki/BA662/)
examines BA662 offsets and [Lemus](https://lemusdev.org/ro-mono-101)
describes an IR3109 in a different circuit. Neither provides JP-8
stage distortion at known drive. Buffer clipping, frequency-dependent
device gain and slew remain outside the model.

## Voice calibration

**VCF spread** scales a [fixed synthetic bank](../../src/filter/variation.rs)
from zero to full strength with 10 ms smoothing. Each signed rank column
has zero mean over the eight physical voices. At maximum the ranges are
±5 cents tune, ±0.3% each for tracking and width, ±2% HPF rate, ±1%
feedback, ±1% per pole capacitance, ±2% per pair voltage scale and
±0.01 pair imbalance. These are design choices for listening tests.
Nominal Late full resonance spans 3.7917–3.8683. Physical allocation
keeps the same profile through retriggers, steals and patch changes.

To fit a specific unit, keep spread at zero. Repeat the
[capture procedure](results.md#replacing-estimates-with-measurements)
at the nine positions above for each voice. Measure the HPF after TR19
relative to TP4. Fit the feedback coefficient from small-signal responses
with the HPF bypassed, normalize by full gain and keep that gain as
the service trim. Fit H2 and H3 against drive with resonance disabled.
Use the [native calibration API](../../src/filter/calibration.rs).

- `with_control_curves` accepts monotone HPF corners and normalized
  feedback. It replaces both bias laws for a voice. Measured HPF corners
  already include C45. The other four capacitance corrections still apply.
- `with_ir3109_transfer` takes four saturation scale ratios and four
  signed imbalances in signal order with alternate inversions absorbed.
- `Rf8Processor::set_filter_calibration` installs eight profiles A–H.
  Profiles belong to the instrument and stay outside the patch state.

State v5 adds index 46 and occupies 192 bytes. States v1–v4 and all
factory sounds start at zero spread. The new bias laws apply to older
programs, so the same parameter values can sound different.

Run `cargo test --locked filter:: -- --nocapture` to repeat the experiments.

## RackForge verification

The package passed 61 Rust tests, inspection, smoke tests, the original
MIDI clock regression and eight-voice stress runs on Ember and Alloy
(1,000 blocks of 128 frames). The panel check found 47 controls and
verified host updates in both directions for VCF spread.

The installed Wasm loaded all eight factory states saved by 0.7.0 at
44.1, 48 and 96 kHz. All 24 cases preserved the existing 46 values
and added zero spread. The 4,096-frame renders with eight notes and
MIDI clock matched fresh 0.8.0 preset loads byte for byte. Full spread
changed all 24 renders and saving then restoring v5 reproduced each one
exactly. These comparisons test patch migration within the new engine.

A symmetric-stage fast path preserved the 4,096-frame output in 72
comparisons (eight programs, three rates, spread 0, 0.6 and 1). The
final stress runs took 0.615 and 0.624 times the audio duration on
Ember and Alloy. Earlier runs varied with machine load and occasionally
exceeded real time on both 0.7.0 and the pre-optimization build. These
timings are local observations, not deadlines guaranteed by the plugin.
