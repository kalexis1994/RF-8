# RF-8 0.22.1 pulse and vibrato reference checks

[Previous fit](modulation_depth.md) · [Comparator check](../../src/oscillator/measurements.rs) · [Audio test](../../src/lfo/service_test.rs) · [Model sweep](../../src/module_controller/service_sweep.rs)

## Evidence from original instruments

The public references checked do not provide a complete series pairing
slider positions or stored bytes with pulse widths and pitch deviations
from an identified Jupiter-8. Three kinds of evidence remain useful.

- Roland's [service notes, sheet 26 §11](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=26)
  and [sheet 29 §22](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=29)
  specify adjustment targets. The [other scan](https://www.polynominal.com/roland-jupiter8/roland_jp8_service_manual.pdf#page=33)
  documents the same procedure. These are instructions, not measured sweeps.
- [Encore's JP8MK specification, pp. 22–23](https://www.encoreelectronics.com/jp8mk.pdf#page=22)
  gives the suggested command ranges for bytes 02 and 04. It does not
  specify the resulting analog gain. [Roland's published specifications](https://support.roland.com/hc/en-us/articles/201945109-JUPITER-8-Technical-Specifications)
  give oscillator controls and LFO rate limits without intermediate curves.
- [AMAZONA's comparison with a 12-bit JP-8](https://www.amazona.de/test-black-corporation-ise-nin-synthesizer-roland-jupiter-8-clone/)
  describes narrower pulses on the original than on the ISE-NIN.
  [TAL](https://tal-software.com/products/tal-j-8) describes calibration
  against its own synth. Neither page supplies a numerical sweep.
  [Legowelt's captures](../legowelt_screening.md) provide real audio
  without a control log. Their fitted commands remain RF-8 equivalents.

## Corrected manual endpoint

The range pointer in the §11 setup is at **2 feet**. RF-8 0.22.0 used
8 feet. [Sheet 25 §6](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=25)
places A3 at 884 Hz and at 3536 Hz on the 2-foot setting. With A2 at
442 Hz in the normal range, the physical C2 key therefore drives
442 × 4 × 2^(−9/12) = 1051.26 Hz during §11. The narrow 30 µs
interval is **3.1538%** of that cycle. Reversing TP4 polarity swaps
mark and space. Measure the shorter interval.

The scanned comparator uses the corrected ratio. Direct retains its
previous limit for host automation. The section 11 regression now uses
the scanned manual command, MIDI 60, VCO-1 range +2 octaves and the
actual pitch converter. Integrating a cycle across fractional edges
gives 30.005 µs at 44.1, 48 and 96 kHz. At 8 feet the same duty lasts
about 120 µs. This checks a model before the audio filter. The exact
TP4 edge shift on a particular voice remains unknown.

## Vibrato and panel law

Section 22 specifies a 442 Hz reference and a two-octave total swing
with the high pitch at twice the reference. A square LFO at full depth
through the RF-8 audio output gives the following plateau estimates.
Use rising zero crossings within each settled interval at 48 kHz.

| Pitch interface | Low (Hz) | High (Hz) |
| --- | ---: | ---: |
| Service target | 221 | 884 |
| RF-8 14-bit | 220.9837 | 883.9660 |
| RF-8 12-bit | 221.1704 | 884.7142 |

[Panel C, sheet 21](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=21)
shows VR3 (10 kΩ linear), R3 (560 Ω below the track) and R2 (4.7 kΩ
from wiper to ground). For fractional travel x, the upper leg is
10 kΩ × (1 − x) and the lower leg is (560 Ω + 10 kΩ × x) in parallel
with 4.7 kΩ. With a high-impedance ADC and nearest rounding to 255,
panel marks 0 through 10 predict codes 12, 29, 44, 57, 71, 86, 104,
125, 154, 194 and 255. The low endpoint differs by one count from
Encore's recommended 13. The PWM slider VR5 lacks the same load.

The panel calculation is a test hypothesis. The ADC, firmware mapping
and actual panel positions still require confirmation before replacing
the factory vibrato taper. At code 29 the nominal square plateau is
14.480 cents. The **sine fundamental** at the same command is 15.581
cents. Comparing those two quantities as if they were interchangeable
would falsely validate the low-depth fit. Against Long 2 (14.522 cents),
the profile fitted on Long 1 still gives 14.478 cents and a +0.00082 Hz
rate error. The shipped model retains nominal gain and timing.

## Revised comparison

The [calibration example](../../examples/calibrate_pwm/main.rs) now gives
the following medians after selecting the closest manual command again.

| Synth Short PWM less res | Hardware (%) | RF-8 code | RF-8 (%) |
| --- | ---: | ---: | ---: |
| 1 | 13.4387 | 206 | 13.4192 |
| 2 | 29.5655 | 128 | 29.5526 |
| 3 | 49.0211 | 31 | 48.9885 |

The fitted slow LFO at code 224 gives a center of 29.822% and a
19.252 percentage point half swing against 29.794% and 19.257 in
Long 3. At code 255 the rendered slow sine spans 4.198–49.002%.
The ENV-1 recovery check on Long 2 worsens slightly from 0.283 to
0.300 percentage points RMS with the new nearest code 230. Retain the
documented manual endpoint rather than tuning it to the recordings.

## Reproduce and validate

```sh
cargo test --locked --lib section_eleven_uses -- --nocapture
cargo test --locked --lib scanned_vibrato_reaches -- --nocapture
cargo test --locked --lib predict_all_modulation_codes -- --nocapture
cargo run --release --locked --example calibrate_pwm -- local/references/Legowelt_JP8 local/pwm-0221.csv
```

The third command prints CSV lines prefixed with `prediction,` for
each nominal DAC code. Pulse columns are model thresholds before
filtering. Vibrato is the square-wave peak in cents. Keep the slider
estimate separate from measured byte values.

For an independent check, log instrument revision, voice, panel mark,
command byte and gate time. Record a single pulse oscillator with fixed
pitch in manual and LFO modes separately. Collect short/long interval
ratios over multiple LFO periods. For vibrato freeze PWM, measure base
pitch and both plateaus with square modulation, then repeat with a sine
and fit its fundamental. Include the low codes around 13–32. Reserve a
second voice and some intermediate settings for testing the fit.
