# JP-8 oscillator measurements and the VCO-2 sine level

**Decision for RF-8 0.4.0.** Keep the present gain. The schematic labels
the sine at IC13A as ±5 V. The service calibration at TP4 uses a pulse.
A repair report offers a useful saw reference but leaves the healthy
IC13A swing unresolved. A separate diode measurement predicts about
8.47 Vpp in the reduced circuit, within 0.2 dB of RF-8.

## What the original instrument evidence establishes

| Source | Observation | Applicability |
| --- | --- | --- |
| [Roland module drawing, p. 12](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=12) | The sine annotation points to IC13A pin 1, before R83A, IC14A, the VCO-2 level stage and IC24. TP2A is the comparator output at pin 7. | ±5 V is a drawing reference. There is no stated tolerance or measurement record for the sine at pin 1. |
| [Roland service adjustment 12, p. 27](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=27) | The VCO-2 waveform pointer in the setup graphic selects variable pulse. The test uses A2 and MOD TP4, first adjusting VR13, then moving the source mix to VCO-2 and adjusting VR15. | The 10 Vpp target checks each level path under this setup. It cannot establish the upstream sine amplitude. |
| [14-bit JP-8 with Groove MIDI, posts 1, 7 and 12](https://www.sequencer.de/synthesizer/threads/jupiter-8-voice-broken.44865/) | The owner compares a faulty voice with working voices. Post 7 reports a 10 V saw on the healthy comparison and a sine at IC14 pin 12. The 2 V sine entry belongs to the failed side. | The general 10 V convention is weak support for nominal levels. The same post describes 0–10 V signals and confusing IC14 supplies. It gives no calibrated healthy sine trace or separate extrema. The square readings at TP1B/TP2B in post 1 are different nodes. |
| [Sound On Sound, The Oscillator Section](https://www.soundonsound.com/reviews/arturia-jupiter-8v) | The author reports roughly 2.5 dB of increase when mixing unison saws on his own JP-8. | Useful future check for the source mixer and relative phase. It gives no absolute IC13A voltage. |
| [JP-8 restoration, oscillator thermal coupling](https://jup8restoration.wordpress.com/2018/02/23/roland-jupiter-8-voice-board-repair/) | The restorer found two other temperature-compensating resistors detached from 3046 packages. | A physical mechanism for different tuning stability. There is no temperature series to fit. |

The search covered public service scans, repair and owner discussions,
hardware comparisons and component data. No accessible trace located here
reports a healthy IC13A pin 1 with vertical scale and operating conditions.
No usable set of sixteen signed tuning offsets, timed LOW resets or
capacitor discharge widths was found. Neither a replica nor a software
emulation is a substitute for an identified original board.

## Independent measurement of the diode type

[Lithium Grim's 2021 comparison](https://lithiumgrim.jouwweb.nl/blog/645383_magic-diode-comparison)
used a Peak DCA75 Pro and selected a representative trace from at least
five samples of each type. The [silicon data file](https://lithiumgrim.jouwweb.nl/_downloads/72a717833f193fe7620f88cc0f15e21c)
contains a 1S2473 trace in the second voltage/current pair. Points 3 and 4
bracket the modeled peak junction voltage. They give about 4.45 µA at
356 mV and 32.98 µA at 456 mV. The file reports mA. These are discrete
components with no established connection to the JP-8 production lot.

The [DCA75 specifications, p. 41, rev. 1.7](https://www.digikey.com/htmldatasheets/production/3448737/0/0/1/dca75.pdf#page=41)
list a 13.1 µA nominal resolution for load current measurement in the
0–12 mA range and associate this range with PN sweeps. The export does
not establish the exact range or averaging. Treat the low readings with
caution. The decimal places in the file do not establish precision.

## Reproduce the sensitivity check

Run `cargo run --locked --example compare_sine_levels` in the repository.
The [offline calculation](../../examples/compare_sine_levels.rs) solves
the static current balance at the two extrema independently of the audio
table. It uses the [same resistors and ideal transistor assumptions](circuit_model.md#vco-2-loaded-fold-and-diode-pair)
as 0.4.0. Both diodes are assumed identical. At the negative peak the
collector equals the emitter at the modeled saturation boundary. At the
positive peak the fold reaches 10 V. DC gain is 11.

| Diode approximation | IC13A static swing |
| --- | ---: |
| RF-8 fit to the [ROHM curve, Fig. 2](https://datasheet.octopart.com/1S2471-Rohm-datasheet-101927.pdf#page=2) | 8.2833 Vpp |
| Log current versus voltage through bench points 3 and 4 | 8.4687 Vpp |
| Log current versus voltage through points 5 and 10, excluding the weakest readings | 8.4689 Vpp |
| Straight line in current through points 3 and 4, sensitivity check only | 8.1396 Vpp |

The two log fits come from the same device trace. Their agreement tests
fit sensitivity. It does not quantify variation across parts. These are
static predictions. The [10 Hz RF-8 result](refinement_results.md) includes
the feedback capacitor and interval averaging.

For +5 V output the junction would need +454.5 mV. With a 10 V fold,
only 5.48 µA remain for the diode pair after the resistors. The low-current
log fit predicts about 32 µA there. The data therefore give little reason
to force 10 Vpp by changing the diode fit alone. A digital gain change
before the selector would also alter cross modulation.

## The next discriminating capture

For a documented healthy voice, record the revision, warm-up, note,
footage, fine tune, sync, cross modulation, probe loading and DC coupling.
With sync and modulation off compare IC11A pin 6, TR11A collector, IC13A
pins 3 and 1, and TP4 for the same note. Preserve volts per division,
timebase, DC extrema and probe attenuation. Repeat with saw and pulse
without changing trims. A paired sine/saw recording with fixed downstream
gain can check relative level and harmonics but cannot recover absolute
node voltage from normalized audio.
