# RF-8 0.18.0 output verification

[0.19.0 evidence and tests](hardware_evidence.md) · [Circuit assumptions and sources](circuit_model.md) · [Network tests](../../src/output_stage/tests.rs) · [Frequency tests](../../src/output_stage/frequency_tests.rs) · [Processor tests](../../src/output_stage/processor_tests.rs)

All results below are simulations. The [Roland service drawing](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=19)
supplies the wiring and component values. No loaded output traces from
a physical JP-8 were used to fit these results. Reproduce the numerical
checks with `cargo test --locked output_stage -- --nocapture`.

## Loaded volume, line and headphones

The test checks current balance at both nodes for 101 positions of VR1.
Normalize to the open-circuit average of the two IC1 outputs.

| Volume | Top voltage ratio | Wiper voltage ratio |
| ---: | ---: | ---: |
| 0% | 0.657640 | 0 |
| 25% | 0.648423 | 0.127069 |
| 50% | 0.624519 | 0.228319 |
| 75% | 0.583052 | 0.342774 |
| 100% | 0.509745 | 0.509745 |

At full travel the Mix path has twice the small-signal voltage of
either part jack in Whole mode. Opposite, equal bus inputs cancel.
With −1 V at one IC1 output and the other grounded, the settled Mix
voltages are as follows.

| Line load | Direct | Pad |
| ---: | ---: | ---: |
| 1 kΩ | 0.241735 V | 0.026276 V |
| 10 kΩ | 0.421732 V | 0.045840 V |
| 100 kΩ | 0.455660 V | 0.049528 V |

The switch ratio is −19.276 dB at all three loads. The
[panel designation](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=5)
is nominally −20 dB. XLR and Phones are independent of the pad.

The following test puts −1 V on both summers and grounds the wipers
to isolate the physical phones tap. The plugin monitor separately
mutes at zero. Voltages are across one ear with both ears connected.

| Load per ear | Low | Medium | High |
| ---: | ---: | ---: | ---: |
| 8 Ω | 0.012348 V | 0.029929 V | 0.048810 V |
| 32 Ω | 0.047457 V | 0.108955 V | 0.168156 V |
| 600 Ω | 0.461858 V | 0.653239 V | 0.736106 V |

The differential XLR high-pass corners are 5.37504 Hz at 600 Ω,
0.63532 Hz at 10 kΩ and 0.06728 Hz at 100 kΩ. Decay ratios over
10 ms agree with the RC equation to within 10⁻¹⁰ at host rates of
8, 44.1, 48, 96 and 384 kHz. The test also checks DC rejection,
independent IC1 and 4556 limits and the assumed headphone drive budget.

## Frequency check

Drive one bus with an inverted 1 V peak sine and hold the other at zero.
Use full Volume, 10 kΩ line, direct level, 600 Ω XLR and 8 Ω phones at
Medium. Discard 250 ms, then project 50 ms of the four-times-rate output
onto sine and cosine. This excludes the host limiter, monitor gain and
decimation filter. The analytic reference assumes an ideal XLR inverter.

| Frequency at 48 kHz host | Mix Vpk | Line Vpk | XLR Vpk | Phones Vpk |
| ---: | ---: | ---: | ---: | ---: |
| 20 Hz | 0.421732 | 0.210866 | 0.234414 | 0.011599 |
| 1 kHz | 0.421713 | 0.210857 | 0.242722 | 0.011599 |
| 20 kHz | 0.412861 | 0.206431 | 0.237591 | 0.011459 |

At 20 kHz and a 48 kHz host rate the original linear interpolation
lost up to 0.270 dB against the continuous reference. Quadratic
integration reduced the largest discrepancy to 0.03524 dB. At a
192 kHz host rate it was 0.000215 dB. These compare mathematical
implementations of the same nominal network.

## Host integration

- State v13 stores 67 controls in 272 bytes. The migration test covers
  all eight v12 programs and checks rejection of nonfinite, out-of-range,
  fractional and truncated state data.
- Switch from Mix to each other connector at frame 733 of a 2,048-frame
  render with eight held notes. Both stereo channels agree. Rendering
  in one block or two gives the same samples. After the switch the
  samples equal a render monitored through that jack from the start.
- The panel test checks 67 controls, eight factory programs, displayed
  connector and switch labels, and two-way parameter messages.

- The Wasm comparison covered eight programs, four jacks and 44.1,
  48 and 96 kHz. Each of the 96 cases loaded a v12 state from 0.17.0,
  preserved the 61 earlier values byte for byte and checked all six
  new defaults. After editing the jack and loads, a second instance
  recalled the v13 state and reproduced identical samples.
- A 1,280-frame window was too short for Glass at 96 kHz on padded
  Line and Low Phones. In a 6,400-frame check with 47 kΩ line and
  32 Ω phones, the first sample above 10⁻⁷ magnitude was at frame
  1,749 on each route. Changing only ENV-2 attack to zero moved that
  crossing to frame 11. The factory program remains unchanged.

## RackForge timing

Package inspection, audio smoke tests and the MIDI clock regression
passed on the unpacked and test-installed builds. The stress runs used
eight voices, 1,000 stereo blocks of 128 frames at 48 kHz. Each run
rendered 2.667 s. The numbers below are elapsed time divided by audio
duration. Two local installation comparisons reversed version order.

| Version | Alloy | Ember |
| --- | ---: | ---: |
| 0.17.0 | 1.215 / 1.054 | 0.738 / 0.909 |
| 0.18.0 | 1.027 / 0.984 | 0.785 / 0.739 |

The initial unpacked runs during concurrent builds reached 3.914 on
Alloy and 3.173 on Ember. The installed 0.18.0 processes used about
1.95–2.06 CPU seconds including startup. Background load varied.
Ratios above one missed real time. Individual block deadlines and
eight-voice operation on an idle system need separate verification.

## Bench work

Record the board revisions and trace the labeled jacks to BJ1 and BJ2.
Compare both IC1 outputs with each top and wiper of VR1 as it moves.
Record Mix, both part outputs and the two legs of each balanced pair
simultaneously. Repeat with known line and differential loads. Include
slow sweeps, stepped levels, overload recovery, idle noise and DC.
Confirm the phones tap at zero Volume using equal resistive dummy loads
and measure each switch position. Verify the C11–C14 and OPH139
capacitor markings and the actual op-amp part numbers before fitting.
