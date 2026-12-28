# RF-8 0.9.0 amplifier calibration and verification

See [the 0.10.0 update](hardware_evidence.md) for the revised control
network, service trim, measurements and calibration API.

[Model](circuit_model.md) · [Service checks](../../src/amplifier/tests.rs) · [Response tests](../../src/amplifier/response_tests.rs)

All numbers below are RF-8 simulations unless explicitly identified as
a service target or a component measurement.

## Service checks

[Roland adjustments 18 and 19, page 28](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=28)
specify 3 V peak to peak at TP6 and minimum DC shift on key presses
with the source grounded. The later controller fixes R212 at 10 kΩ.
The early procedure first sets a common VR5. The tests use the later
procedure and keep the output limiter outside the measurement.

1. Inject a 10 Vpp square at TP4 using C2 at 442 × 2^(−9/12) Hz.
   Open the HPF, maximize the Late low-pass cutoff, set resonance,
   tracking and modulation to zero, and hold ENV-2 and VCA Level at
   full scale. Check TP6 during the final 50 ms of a 250 ms run.
   At the VR18 midpoint of 23.5 kΩ the first run gave about 2.957 Vpp.
   Set VR18 to 22.35 kΩ for a nominal 3 Vpp. The 48 kHz four-pole
   trim range is 2.284–4.194 Vpp. This fits the level target and
   does not uniquely identify the controller voltage or transistor gain.
2. With zero audio, compare TP6 at zero and full envelope. Centered
   VR17 and a matched pair yield zero shift. A +250 µV offset gives
   −35.58 mV. The numerical VR17 null is at 41.62% of travel.
   [Open Music Labs](https://www.openmusiclabs.com/wiki/BA662/)
   reports 250 µV and 30 µV on two BA662A devices. Those measurements
   illustrate component mismatch without identifying a JP-8 voice.

| Host rate | Two poles, Vpp | Four poles, Vpp |
| ---: | ---: | ---: |
| 44.1 kHz | 3.00083 | 3.00024 |
| 48 kHz | 3.00084 | 3.00029 |
| 96 kHz | 3.00076 | 3.00020 |
| 192 kHz | 3.00085 | 3.00029 |

## Control and audio transfer

Vary either control with the other held at maximum. The normalized
steady gains separate the effect of the two control paths.

| Position | VCA Level | ENV-2 |
| ---: | ---: | ---: |
| 0% | 0 | 0 |
| 25% | 0.27945 | 0.20605 |
| 50% | 0.55461 | 0.46989 |
| 75% | 0.79782 | 0.73475 |
| 100% | 1 | 1 |

With full level and a bipolar square LFO, the modeled modulation
depth (maximum − minimum) / (maximum + minimum) is 0%, 1.26%, 2.94%
and 5.77%. The owner's manual constrains the order only. An independent
current solve over four trims and 4,000 envelope values each found
1.24 nA maximum absolute error or less. The combined output step
matches the continuous two-pole reference within 1e−12 normalized
units from 8 to 384 kHz.

Inject a coherent 1 kHz sine at the VCA input with no modulation,
nominal balance, full envelope and full level. Measure one complete
cycle after three settling cycles at 192 kHz internal rate. Gain uses the
normalized host scale before decimation. THD is RMS H2 through H9
relative to H1. The VCO, filter, FIR, volume and limiter are excluded.

| Selected input | Fundamental gain | THD |
| ---: | ---: | ---: |
| 0.4533 Vpp | 1.005804 | 0.00355% |
| 2.2667 Vpp | 1.003243 | 0.08844% |
| 4.5333 Vpp | 0.995352 | 0.35098% |
| 9.0667 Vpp | 0.965371 | 1.36124% |

At 4.5333 Vpp and +250 µV residual offset, H2 reaches −66.14 dBc.
Balanced H3/H1 agrees within 0.2% relative at 192 and 768 kHz internal
rates. The original IC28 spectrum at these levels remains unknown.

## Reproduction and next measurements

Run `cargo test --locked amplifier:: -- --nocapture`. State v6 adds
VCA Level at 47 and VCA LFO Mod at 48, with defaults 1 and 0.
The installed Wasm migrated all eight v5 factory programs at 44.1, 48
and 96 kHz. A 4,096-frame chord with clock events matched the new
factory render in every case. Level zero silenced each case. Tremolo
position 3 changed the output and restored byte for byte after recall.

For hardware comparison, record the serial number and board revisions.
Capture TP4, the selected VCF tap, TP7, LM-39 and loaded TP6 together
at multiple level and sustain positions. Include both LFO plateaus at
all four switch positions, the rising and falling transitions and a
grounded-input gate sequence. Confirm R110 and unpedalled IC12 bias.
Fit level and balance separately for each voice, then compare harmonic
ratios across drive levels. Use `AmplifierCalibration::from_trims`
and `Rf8Processor::set_amplifier_calibration` in A–H order. Until such
measurements exist, all voices start with the same service settings.
