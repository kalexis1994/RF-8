# RF-8 0.7.0 • VCF measurements and calibration

[Nominal circuit](circuit_model.md) · [First experiment](results.md) ·
[Panel implementation](../../src/filter/controls.rs)

## What was measured on a Jupiter-8

In the filter section of [Gordon Reid's Sound On Sound review](https://www.soundonsound.com/reviews/arturia-jupiter-8v),
Reid describes averaging the spectrum of filtered white noise. His original
Jupiter-8 reached roughly **7 kHz** without control modulation and extended
above the audible range with modulation. He also tested the instrument
used by Arturia and found its response close to the software. The often
quoted **15.5 kHz** value belongs to his software test. The report gives
no independent numeric endpoint for that second keyboard.

The article describes no sustained self-oscillation at either slope.
[AMSynths' IR3109 history](https://amsynths.co.uk/2022/04/06/all-about-the-ir3109-chip/)
also describes input compensation and the distinction between panel and
trimmer resonance. Both RF-8 panel settings retain decaying resonance.
The higher workshop setting remains accessible in Rust.

The 7 kHz observation is useful but lacks an accompanying numerical
spectrum, cutoff criterion, resonance position, voice ID and board
revision. An unmodulated endpoint alone cannot identify VR19 width,
VR20 tune or which calibration Reid's unit used. We found no public set
of matched TP4, TP5, IC27 pin 15 and TP6 traces covering both slopes,
drive levels and all eight voices. The following profiles therefore use
Roland's documented adjustments. Neither is labelled as a specific unit.

## Two calibration procedures

[Roland service notes, second edition, p. 27](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=27)
give alternate values starting at the printed **0600** serial suffix.
The [change information on p. 32](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=32)
also identifies an early group of 500 instruments. The VCF selection is
independent of the pitch DAC and firmware changes.

Read ten horizontal scope divisions. Adjustment 14 keeps the same
auxiliary bias at the two endpoints. Adjustment 16 independently anchors
442 Hz with the auxiliary modulation removed.

| Calibration | Low timebase | High timebase | Biased span | Panel anchor |
| --- | --- | --- | --- | --- |
| Early | 1 cycle in 10 ms | 1 in 50 µs | 100 to 20000 Hz | 5 / 10 |
| Late | 1 cycle in 20 ms | 5 in 200 µs | 50 to 25000 Hz | 4 / 10 |

Assume a linear slider in octave space. With normalized cutoff x, the
two unmodulated pole requests are

```text
Early = 442 × 200^(x − 0.5) Hz
Late  = 442 × 500^(x − 0.4) Hz
```

The resulting unmodulated ranges are 31.25–6250.82 Hz and
36.80–18399.43 Hz. The normalized contour values needed to reproduce
the biased width exercise are 0.27965 and 0.07371 respectively. Both
use the same six-octave ENV span and middle-C tracking pivot.

RF-8 initializes each patch at its stored calibration. Changing it during
playback interpolates in log frequency and slews the two gain trims with
the same 10 ms time constant. This transition is a software convenience.
The physical filter states continue through the change.

## Which frequency is being reported?

[The spectrum test](../../src/filter/spectrum_tests.rs) applies a 0.5 mV
impulse at the centered TP4 equivalent and evaluates the pre-decimator
response with Goertzel analysis. Host rate is 192 kHz, internal sample
rate 768 kHz. Set panel cutoff to maximum, HPF to zero and modulation
to zero. Compare half power relative to 250 Hz at zero resonance with
the frequency of highest gain at full resonance. The test measures the
simulated filter independently of the oscillator spectrum and VCA.

| Profile | Tap | Pole request | Half power | Resonant peak |
| --- | ---: | ---: | ---: | ---: |
| Early | 12 dB/oct | 6251 Hz | 4059 Hz | 6055 Hz |
| Early | 24 dB/oct | 6251 Hz | 2746 Hz | 6048 Hz |
| Late | 12 dB/oct | 18399 Hz | 11933 Hz | 18223 Hz |
| Late | 24 dB/oct | 18399 Hz | 8060 Hz | 18221 Hz |

For example, 7 kHz lies between the early resonant peak and the late
four-pole half-power point. Those quantities are measured at different
resonance settings. Treating either as an exact match would select a
different trim from the same observation.

## Matching the drawings

Use the [same pulse test as 0.6.0](results.md#bench-trim-and-production-decay)
with A2 for Early and E3 for Late. The target of 0.25 is the ratio of the
two excursions in adjustment 17. For the [LFO drawing on p. 29](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=29)
use C2 and C4 respectively at 2′. The target is 0.50 for the smaller
settled swing divided by the larger one. The input is a centered 10 Vpp
square wave. The effective loop gains and LFO depths are simulation fits.

| Profile | Loop gain | Decay ratio at 384 kHz | At 48 kHz | LFO octaves | Swing ratio |
| --- | ---: | ---: | ---: | ---: | ---: |
| Early | 3.50 | 0.24872 | 0.24958 | ±2.93 | 0.50128 |
| Late | 3.83 | 0.25172 | 0.27325 | ±2.49 | 0.50027 |

Keeping the late trims in the early test gave 0.75535 and 0.70646 at
the reference rates. The two fitted trims matter independently of the
cutoff span. Reproducing a drawing does not independently verify its
interpretation or the taper at intermediate slider positions.

## Measured components and per-voice adjustments

[Open Music Labs](https://www.openmusiclabs.com/wiki/BA662/) reports
30 µV and 250 µV offsets on two original BA662A devices. The selected
part came from a TB-303. Neither result identifies an IC25A or IC26A
in a particular Jupiter-8. The factory profile uses zero offset. The
[profile tests](../../src/filter/profile_tests.rs) apply the two measured
magnitudes independently to assess sensitivity. Their signs are example
choices.

- IC26A sees an attenuation of 470 / 150470. A positive 250 µV error
  refers to 80.04 mV in the HPF sensing loop. The test checks the
  capacitor state at a 1 kHz corner. Zero HPF bypasses this path.
- IC25A sees 1500 / 101500. A positive 30 µV error refers to 2.03 mV
  before the resonance gain. This term enters the differential pair
  after the two coupling networks. It vanishes with zero resonance.
  The subsequent output coupling removes steady DC.

The native [voice calibration API](../../src/filter/calibration.rs)
now accepts VR19 width independently of tuning and key tracking.
Use the measured octave span between the two biased workshop readings
divided by the nominal span. A service profile with an explicit VR14
gain overrides the panel profile's maximum for that physical voice.

```rust
use rf8::{FilterCalibration, Rf8Processor};

let mut board = [FilterCalibration::default(); 8];
// Sensitivity example only. Replace with signed readings per voice.
board[0] = board[0].with_width_scale(0.98).unwrap()
    .with_ba662_offsets_uv(250., 30.).unwrap();
let mut processor = Rf8Processor::default();
processor.set_filter_calibration(board);
```

Actual slider curves for HPF and resonance, OTA gain versus bias,
large-signal distortion, capacitor tolerances and loaded VCA response
still need paired measurements. The 3 kHz ceiling used here was superseded by the
[0.8.0 bias model](control_curves.md). The measurement sequence is in the [capture plan](results.md#replacing-estimates-with-measurements).

## Reproduction and compatibility

Run `cargo test --locked filter:: -- --nocapture`. All 53 native tests
passed. RackForge passed inspection, smoke, MIDI clock and 1000 blocks
of 128 frames with eight voices on Ember and Alloy. The measured
real-time ratios were 0.440 and 0.436 on the test machine.

Parameter 45 is VCF calibration, 0 for Late and 1 for Early. State v4
uses 188 bytes. Earlier states read as Late. The installed Wasm loaded
all eight 0.6.0 factory states at 44.1, 48 and 96 kHz. For a 4096-frame
eight-note and clock sequence, all 24 Late renders matched the 0.6.0
audio byte for byte. Early produced different audio in every case and
restored exactly after saving, changing presets and reloading.
