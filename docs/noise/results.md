# RF-8 0.14.0 noise verification

[Hardware references and model limits](circuit_model.md) · [Board tests](../../src/controller_noise/tests.rs) · [Processor tests](../../src/controller_noise/processor_tests.rs)

These are deterministic Rust simulations. The original instrument supplies
a service target and schematics. We have no calibrated noise recordings
from either controller revision.

## TP4 and range

At a 48 kHz host rate the four mixer substeps align with the 192 kHz
board clock. The following values use the first two seconds of controller
A–D, before the voice filters or decimator. The peak is the largest
absolute value. The final column divides the sum of squared adjacent
differences in LOW by the corresponding sum in NORMAL.

| Board | NORMAL RMS | LOW RMS | NORMAL peak | LOW peak | Difference ratio |
| --- | ---: | ---: | ---: | ---: | ---: |
| Early | 0.83272 V | 0.62442 V | 2.7841 V | 2.7992 V | 0.001431 |
| Late | 0.83277 V | 0.92970 V | 3.1708 V | 4.1585 V | 0.007093 |

Six times the NORMAL RMS gives about 5 V for both profiles by design.
Neither LOW run reached the protection rails. The inter-controller
cross product divided by A–D energy was 0.00147 early and 0.00209 late.
A separate small-signal test excites the isolated LOW feedback sections
with a sine for 40 cycles and discards the first ten. The measured
power changes were −3.01033 dB at 72.343 Hz and −3.01030 dB at 88.419 Hz.
The complete path includes additional poles and coupling capacitors.

## Response to a change in source level

Double the RMS applied at TR8 after one second, return to nominal after
3.02 seconds and record the NORMAL output. The transient windows last
20 ms. The settled windows start after another two seconds and last one
second. All entries are volts RMS.

| Board | Initial | First increase | Sustained | First decrease | Restored |
| --- | ---: | ---: | ---: | ---: | ---: |
| Early | 0.8328 | 1.6554 | 1.6645 | 0.8349 | 0.8321 |
| Late | 0.8340 | 1.6147 | 1.0746 | 0.5608 | 0.8313 |

The gain loop reduces the level excursion and briefly undershoots when
the drive returns to nominal. The amount of compression and recovery
time depend on the provisional TR33 gain law. C90 discharge is separately
checked against the analytic open-diode exponential.

## Reproduction

Run `cargo test --locked -- noise tr7 --nocapture` from the repository root.
Run `cargo test --locked` for the entire instrument.

- At 8, 8.001, 44.1, 48, 96 and 384 kHz the board reaches identical
  NORMAL node voltage after one second. The integrated audio area
  agrees to within 10⁻⁸ V·s. This does not imply identical host spectra.
- At 8, 44.1, 48, 96 and 384 kHz the held LOW voltage after the first
  acquisition at an 11 Hz LFO rate agrees across rates within 0.1 µV.
  The [capture test](../../src/lfo/capture_tests.rs) includes a fractional edge.
- The processor tests switch board and range at frame 719 with eight
  voices at 44.1 kHz. Splitting the host block there produces identical
  output. Muting E–H leaves the first four notes unchanged and affects
  the fifth. Separate tests cover mixer and X-MOD routing, trim bounds,
  retained charge, detector polarity, output protection and state migration.
- The packaged Wasm loaded all eight previous v9 factory states at
  44.1, 48 and 96 kHz. Each retained its original 58 values. The four
  board and range combinations rendered distinct audio and recalled
  exactly at each rate. RackForge passed smoke, DIN clock and two
  eight-voice 1,000-block stress runs with Ember and Alloy.

## Measurements still needed

For each controller record its board number, IC3 marking, range, VR1
resistance where present, supply voltage, probe loading and bandwidth.
Capture both TP4 outputs together for at least 30 seconds in each range.
Preserve calibrated time-domain samples. Report DC, RMS, percentiles,
crest factor, spectral density and cross-spectrum with confidence bounds.

On the revised board, simultaneous IC3, C90 and IC4 traces during a
repeatable level change would constrain detector response and gain.
On the early board, compare both TL082 outputs and the LOW inverter.
Capture TR7 input and C4 together during range switching to check charge
retention, aperture and the influence of the sampling load. An audio
output alone also includes the voice path and cannot uniquely identify
TR8, the detector or the feedback network.
