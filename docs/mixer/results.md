# RF-8 0.17.0 source mixer verification

[Circuit and references](circuit_model.md) · [Electrical tests](../../src/mixer/tests.rs) · [Host tests](../../src/mixer/processor_tests.rs)

All voltages in the tables are simulated. Roland gives endpoint targets
and design intent. A complete measured sweep with known board revisions
was unavailable.

## Individual levels

The [Roland procedure, §12](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=27)
sets VR13 and VR15 with the sources isolated. The endpoint tests use the
nominal 0–10 V pulse plateaus at host rates of 8, 44.1, 48, 96 and 384 kHz.
A separate test drives the actual VCO integrators at the A2 reference
with a half-width pulse at 44.1, 48 and 96 kHz. Both channels meet the
10 Vpp target within 0.1 mV by calibration. This tolerance describes
numerical agreement alone.

The following table holds one source at zero while measuring the high
plateau of the other. Each column is a separate measurement at module
TP4. The sum may exceed the modeled headroom when both pulses are high.

| Balance | Late VCO-1 | Late VCO-2 | Early VCO-1 | Early VCO-2 |
| ---: | ---: | ---: | ---: | ---: |
| 0% | 10.000 V | 0 V | 10.000 V | 0 V |
| 25% | 8.479 V | 2.763 V | 8.819 V | 1.873 V |
| 50% | 6.854 V | 6.825 V | 6.757 V | 4.645 V |
| 75% | 3.066 V | 8.552 V | 2.372 V | 7.332 V |
| 100% | 0 V | 10.000 V | 0 V | 10.000 V |

The center mismatch falls from roughly 3.25 dB to 0.036 dB. The
remaining asymmetry of the revised circuit follows from the nominal
components and the assumed command scale. Each voice has separate
VR13 and VR15. The nominal late settings are about 5.33 and 5.37 kΩ,
compared with about 6.08 and 9.85 kΩ on the early controller.

| Center control voltage | LM23 | LM25 |
| --- | ---: | ---: |
| Early | 3.283 V | 2.724 V |
| Early with R21 grounded | 3.262 V | 2.893 V |
| Late | 3.248 V | 3.295 V |

The modified board retains the early diode network. Under the assumed
0–5 V command, an exact VCO-2 endpoint would require about 11.00 kΩ
at VR15. RF-8 stops at 10 kΩ. A capture of the DAC and IC2 outputs
would constrain the effective range before changing the calibration.

## Comparison to an original instrument

[Gordon Reid's oscillator comparison](https://www.soundonsound.com/reviews/arturia-jupiter-8v)
reports an increase of about 2.5 dB with two unison saws on his
Jupiter-8. The report does not identify a controller revision, phase,
meter weighting, precise mixer setting or probe location. Use it as a
cross-check on the size of the effect. No multiplier was fitted to it.

The RF-8 test injects equal-frequency 0–10 V ramps at 240 Hz into the
selector loads, at 48 kHz with four substeps. Discard the first period,
subtract the mean of the second and compare module TP4 RMS against
VCO-1 alone (2.81232 V AC). Balance is 0.5 on the late controller.

| Relative phase | Change |
| ---: | ---: |
| 0° | +2.544 dB |
| 45° | +0.872 dB |
| 90° | −0.992 dB |
| 180° | −3.577 dB |

This comparison holds pitch and phase fixed. Free-running, slightly
detuned voices move through different levels. Filtering, the VCA and
RF-8's final output limiter also change the result at the host output.

## Device evidence and numerical references

The [Roland voice schematic](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=12)
identifies IC7 and IC14 as 4052 selectors. With the
[125 Ω proxy](https://www.ti.com/lit/ds/symlink/cd4052b.pdf#page=6),
the common noise bus sees 12.581 kΩ through the four switches. Each
switch lies after the shared bus. Each voice also has a separate
100 kΩ + 330 Ω branch feeding IC18. The nominal pulse trims above
include the extra resistance.

[Open Music Labs](https://www.openmusiclabs.com/wiki/BA662/) measured
input offsets of 30 and 250 µV on two BA662A parts. The selected part
came from a TB-303. Neither reading establishes a JP-8 distribution.
Both IC8 inputs have 470 Ω returns, as do both IC15 inputs. The
roughly 150 nA common input bias reported there largely cancels.
A 10 nA mismatch across 470 Ω corresponds to 4.7 µV. RF-8 leaves the
effective differential offset at zero unless a profile supplies it.

The [input tests](../../src/mixer/input_tests.rs) inject these
offset magnitudes into IC8 while holding VR13 at its zero-offset
service position. The negative case checks polarity sensitivity.

| IC8 offset | TP4 low | Pulse swing |
| ---: | ---: | ---: |
| +30 µV | +8.26 mV | 9.99587 Vpp |
| +250 µV | +68.81 mV | 9.96548 Vpp |
| −250 µV | −68.81 mV | 10.03428 Vpp |

For the saw current check, the reference advances time directly in
66,048 equal intervals per window, with master edges on interval
boundaries. It evaluates the transistor law at each midpoint. Cases
include a 1 kHz master, a nominal 10 kHz slave, 0.77 µs flyback, sync
during a partial cycle and offsets from −5 to +5 mV. Applying the
pair law to the average voltage gave a worst absolute error of 0.05790
in units of bias current. Integrating over the sweep reduced this to
1.83 × 10⁻⁹ in the same cases. These errors refer to the assumed law
and a finite numerical reference. They do not measure hardware accuracy.

The [IC24 tests](../../src/mixer/output_tests.rs) use 32,768 midpoint
steps to check endpoint and mean against an independent time integration
at five host rates from 8 to 384 kHz. The largest discrepancy was
2.06 × 10⁻⁸ V. With C43 initially discharged and a 13.67903 V request
from coincident high pulses, the first 48 kHz substep averages
11.05369 V and ends at +13.5 V. This uses the [TL082-N typical
values](https://www.ti.com/lit/ds/symlink/tl082-n.pdf#page=3).
A real IC24 can have different slew and recovery.

## Electrical and integration checks

Run `cargo test --locked mixer -- --nocapture` from the repository root.
The full suite also exercises oscillator resets, sync, pitch cross-modulation,
noise acquisition, envelopes, filters and the output path.

- Sweep 101 positions per revision for monotonic gain. On the revised
  IC2 network the maximum diode current residual over 1,000 off-grid
  C15 voltages was about 1.28 nA. This tests interpolation against the
  same device law. It gives no physical tolerance for the diode.
- C15 reaches the analytical RC endpoint after 10 ms at each test rate.
  C43 preserves the interval mean of a step. A quarter-period pulse
  produces one quarter of the full plateau current.
- With the four selector loads connected, the one-second controller
  TP4 RMS ratios relative to open circuit are 0.92616 and 0.91838 for
  Late NORMAL and LOW, and 0.92615 and 0.89424 for Early. The TR7 voltage
  sequence remains bit-identical. These are controller bus measurements.
- Eight voices with sync and X-MOD produce the same samples when an
  automated balance change at frame 531 coincides with a block boundary.
  Changing voice E's calibration leaves the first four notes unchanged.
- The Rust tests cover the v11 to v12 migration. The 0.17.0 Wasm
  check loaded 72 v12 states saved by 0.16.0 across eight presets,
  three mixer settings and 44.1, 48 and 96 kHz. Both VCOs used saw,
  Balance was centered and sync was enabled for Early. All 248 state
  bytes round-tripped. Two instances reproduced identical samples on
  recall. The updated DSP changed audio in all 72 cases.

## RackForge timing

Both unpacked and locally installed packages passed audio and MIDI clock
checks. The eight-voice stress command completed 1,000 stereo blocks
of 128 frames at 48 kHz with Ember and Alloy. This renders 2.667 s of
audio. Completion alone does not guarantee real-time operation.

The following paired run used local test installations. Process CPU
seconds include startup. The ratio divides elapsed render time by audio
duration. A value above one exceeds the available time.

| Version | Preset | Process CPU (s) | Elapsed / audio |
| --- | --- | ---: | ---: |
| 0.16.0 | Alloy | 1.938 | 1.060 |
| 0.17.0 | Alloy | 1.922 | 0.806 |
| 0.16.0 | Ember | 1.906 | 0.772 |
| 0.17.0 | Ember | 1.859 | 0.885 |

Earlier 0.17.0 runs from the package directory reached 1.180 on Ember
and 1.749 on Alloy. Other builds were active during verification.
A subsequent installed comparison started with no Rust compiler running.
Ratios for 0.17.0 were 0.774 and 0.779 for Alloy and Ember respectively.
Two more pairs with reversed version order gave 0.461–0.464 for 0.17.0
against 0.446–0.449 for 0.16.0. Background load was uncontrolled.
Record individual block times before relying on eight voices live.

## Hardware measurements still needed

Record both board part numbers and whether R21 has been moved. Capture
C15, LM23, LM25 and module TP4 for each VCO in isolation across the
same balance sweep. Include steady voltages and full-travel steps in
both directions. Measure the selector and TP4 together with pulse,
ramp, triangle, sine and noise. Include DC levels, plateau voltages,
offset, overload symmetry and recovery. For unison comparisons save
relative phase, the raw two inputs and their sum. Probe controller
TP4 with noise selected and deselected to separate selector loading
from the noise generator's own gain.
