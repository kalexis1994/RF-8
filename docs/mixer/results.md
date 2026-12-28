# RF-8 0.16.0 source mixer verification

[Circuit and references](circuit_model.md) Â· [Electrical tests](../../src/mixer/tests.rs) Â· [Host tests](../../src/mixer/processor_tests.rs)

All voltages in the tables are simulated. Roland gives endpoint targets
and design intent. A complete measured sweep with known board revisions
was unavailable.

## Individual levels

The [Roland procedure, Â§12](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=27)
sets VR13 and VR15 with the sources isolated. The endpoint tests use the
nominal 0â€“10 V pulse plateaus at host rates of 8, 44.1, 48, 96 and 384 kHz.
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
VR13 and VR15. The nominal late settings are about 5.35 and 5.41 kÎ©,
compared with about 6.10 and 9.90 kÎ© on the early controller.

| Center control voltage | LM23 | LM25 |
| --- | ---: | ---: |
| Early | 3.283 V | 2.724 V |
| Early with R21 grounded | 3.262 V | 2.893 V |
| Late | 3.248 V | 3.295 V |

The modified board retains the early diode network. Under the assumed
0â€“5 V command, an exact VCO-2 endpoint would require about 11.05 kÎ©
at VR15. RF-8 stops at 10 kÎ©. A capture of the DAC and IC2 outputs
would constrain the effective range before changing the calibration.

## Comparison to an original instrument

[Gordon Reid's oscillator comparison](https://www.soundonsound.com/reviews/arturia-jupiter-8v)
reports an increase of about 2.5 dB with two unison saws on his
Jupiter-8. The report does not identify a controller revision, phase,
meter weighting, precise mixer setting or probe location. Use it as a
cross-check on the size of the effect. No multiplier was fitted to it.

The RF-8 test injects equal-frequency 0â€“10 V ramps at 240 Hz into the
selector loads, at 48 kHz with four substeps. Discard the first period,
subtract the mean of the second and compare module TP4 RMS against
VCO-1 alone (2.81236 V AC). Balance is 0.5 on the late controller.

| Relative phase | Change |
| ---: | ---: |
| 0Â° | +2.544 dB |
| 45Â° | +0.872 dB |
| 90Â° | âˆ’0.992 dB |
| 180Â° | âˆ’3.577 dB |

This comparison holds pitch and phase fixed. Free-running, slightly
detuned voices move through different levels. Filtering, the VCA and
RF-8's final output limiter also change the result at the host output.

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
  TP4 RMS ratios relative to open circuit are 0.9260 and 0.9182 for
  Late NORMAL and LOW, and 0.9260 and 0.8940 for Early. The TR7 voltage
  sequence remains bit-identical. These are controller bus measurements.
- Eight voices with sync and X-MOD produce the same samples when an
  automated balance change at frame 531 coincides with a block boundary.
  Changing voice E's calibration leaves the first four notes unchanged.
- At 44.1, 48 and 96 kHz the Wasm migration check loads all eight
  0.15.0 presets at three Balance positions. It checks the 60 earlier
  parameters byte for byte and confirms the Late default. Further
  renders exercise the three mixer options with all four VCO-2 taps.

## RackForge timing

Both unpacked and locally installed packages passed audio and MIDI clock
checks. The eight-voice stress command completed 1,000 stereo blocks
of 128 frames at 48 kHz with Ember and Alloy. This renders 2.667 s of
audio. Completion alone does not guarantee real-time operation.

In one paired run, total process CPU time including startup was about
1.95 s for each preset with 0.16.0 and 1.80 s with 0.15.0. The elapsed
render time varied considerably while other builds were active. On the
installed 0.16.0 package the observed elapsed/audio ratios ranged from
0.958 to 1.780. Both versions exceeded 1 in some runs. Repeat under
controlled load and check individual block deadlines before relying
on eight voices in a live session.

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
