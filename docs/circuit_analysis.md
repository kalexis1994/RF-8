# Jupiter-8 circuit analysis

[Reference library and pagination](reference_library.md) · [Validation plan](validation_plan.md)

## Pick a hardware revision first

The working reference for future tuning experiments is a late 14-bit unit
with revised module controllers. RF-8 currently uses equal temperament, so
this choice guides measurements without asserting that the engine already
models a specific serial number.

The [service change tables, pp. 32–33](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=32)
separate four changes that are easy to confuse.

| Starting serial | Factory change | Why it matters |
| --- | --- | --- |
| 171700 | Pitch converter moves from 12 to 14 bits, PROM 3.1 | Separate the two tuning models. Earlier instruments can have later boards. |
| 181900 | PROM 3.2 | Record the CPU and optional interface ROM separately. |
| 202100 | Revised modulation circuits on the module controller | Match upper and lower modulation levels to the applicable drawing. |
| 282880 | Standard DCB | Earlier units can have an optional OC-8. A connector alone does not identify the pitch DAC. |

Record actual boards, PROM labels and modifications alongside serial number.
Use pp. 34–38 for the revised boards and pp. 48–50 for early component layouts.

## Voice and control boundaries

The [module board, p. 12](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=12)
shows one complete voice and the second voice's corresponding devices.
Four two-voice boards provide voices A–H (p. 24). Each voice contains two
oscillators, waveform conversion and selection, a mixer, filters, amplitude
control and two contour generators. Several controls originate on a shared
[module controller, p. 11](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=11).
That distinction determines which signals should be correlated across voices.

```text
                          VCO 2 signal -> cross modulation of VCO 1
                          VCO 1 cycle  -> sync input of VCO 2

 VCO 1 -> wave selector --+
                          +-> source mix -> HPF -> IR3109 -> VCA -> part output
 VCO 2 -> wave selector --+                        ^          ^
                                                    |          |
                             selected ENV + LFO + key CV     ENV 2 + LFO
```

The controller drawing shows RAM, latches, an 8-bit conversion path and
4051 multiplexers feeding control destinations. Pitch uses a distinct KCV
path. A global 14-bit quantizer applied to every slider would conflate the
two. The [controller model](controller/circuit_model.md) scans 23 analog
addresses per board and 16 separate KCV holds when Control DAC is
set to 14-bit or 12-bit. The [bench plan](controller/results.md)
covers code weights, switching order, acquisition and leakage.

### Pitch and oscillator core

The [tuning addendum, p. 39](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=39)
uses two reference keys, 24 and 84 in Roland's internal numbering. Their
separation is five octaves. For each oscillator the controller estimates a
slope W in volts per semitone and an intercept T at key 84.

```text
key_voltage(key) = T - W × (84 - key)
ideal W = 1 / 12 volt per semitone
14-bit ideal step over 10 V = 10 / 16384 V ≈ 0.610 mV ≈ 0.732 cents
```

That last number is a converter step at 1 V/octave. It does not specify
oscillator drift or total pitch error. Startup allows two passes while a
manual tune uses one. Model persistent per-oscillator errors before adding
temperature drift. The nominal model quantizes note and range and
defaults to a 440 Hz reference. Oscillators run between notes.

[Owner's manual, pp. 16–18](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=16)
distinguishes triangle and fixed square on VCO 1 from sine and noise on
VCO 2. Both offer saw and variable pulse. The second oscillator's low range
removes keyboard tracking and provides slow modulation. Cross modulation
runs from oscillator 2 to oscillator 1. Synchronization runs the other way.

The [Rust oscillator model](vco/circuit_model.md) tracks nominal capacitor
charge, integrates the selected waveform across fractional resets and
preserves saw and pulse DC on the X-MOD route. [Controller noise](noise/circuit_model.md) is shared
in groups of four. Board revision determines gain control and TR7 routing. The [results](vco/refinement_results.md) separate numerical checks
from open measurements, including shaper symmetry, LOW tuning and TP4
polarity. See also the [comparison projects](vco/public_projects.md).

### Mixer, high-pass and resonant filter

[Owner's manual, printed pp. 18–19](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=19)
describes a continuous blend with equal contributions at center. The
[source mixer](mixer/circuit_model.md) models the two IC2 outputs, the
4052 loading, integrated BA662 saw currents and IC24 slew and rail limits. The early
circuit has a different [center response](mixer/results.md). The
high-pass precedes the resonant filter. The documented low end of the HPF
control passes the input unchanged. RF-8 bypasses the variable HPF at zero.

IC27A on the module board is an IR3109. The [Electric Druid redraw](https://electricdruid.net/roland-filter-designs-with-the-ir3109-or-as3109/)
clarifies why both slopes can share a four-stage state. The output selector
chooses the second or fourth tap. RF-8 now integrates the OTA cascade,
BA662 feedback, input compensation and coupling capacitors before decimation.
See the [circuit derivation](vcf/circuit_model.md) and [workshop experiments](vcf/results.md).
The [two filter calibrations](vcf/hardware_evidence.md) both produce decaying resonance. A separate native calibration
can drive the filter into oscillation. Actual chip curves, control tapers
and loaded outputs still need measurements.

### Low-frequency oscillator

The [late module controller](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=36)
uses a BA662 integrator and Schmitt comparator. Panel A selects the common
source in Whole mode. The [LFO model](lfo/circuit_model.md) derives the
waveforms from that core, samples the existing noise circuit, shapes the
delay and feeds pitch, PWM, cutoff and level. See the
[service comparisons](lfo/results.md) for the separate nominal and workshop
rates and the remaining uncertainty in the delay and waveform amplitudes. The
[performance pad](lfo/hardware_evidence.md) takes a separate path from
the panel return to the pitch and cutoff summers.

### Envelope, key follow and amplifier

The [module schematic](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=12)
shows IR3R01 devices IC39A and IC36A. Envelope 1 can change polarity.
Either envelope can control cutoff. Envelope 2 drives amplitude. Each
envelope can independently shorten attack, decay and release at high keys
([owner's manual, pp. 21–22](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=21)).

The controller's IC50 timer and IC40 switching network feed the key-follow
path. [AMSynths](https://amsynths.co.uk/2019/05/09/roland-ir3r01-clone/)
reports a 68 nF timing capacitor, a roughly 28 kHz source and a 4.7 kΩ
slider load. The [envelope model](envelopes/circuit_model.md) uses the
controller ramp, comparator divider and a provisional duty-to-speed law.
Each chip retains its own charge when triggered again.

[Roland's specification](https://support.roland.com/hc/en-us/articles/201945109-JUPITER-8-Technical-Specifications)
gives 1 ms to 5 s for attack and up to 10 s for decay and release.
[Service adjustment 20, p. 28](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=28)
sets a 6 s attack on the reference voice. RF-8 defaults to 5 s with a
separate 6 s service profile. See [predictions and verification](envelopes/results.md)
for the estimated attack asymptote, tail convention and physical calibration.

The [voice amplifier](vca/circuit_model.md) models the two voice-board
BA662 stages, [two level controllers](vca/hardware_evidence.md),
four tremolo positions and the linear summing buses. [Service checks](vca/results.md) cover level,
balance, control currents and signal distortion.

## Performance, memory and interfaces

- [Assignment and arpeggio, pp. 13–14](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=13).
  RF-8 models Solo with low-note priority and legato. Unison redistributes
  voices as the chord changes. Poly-1 preserves release tails and Poly-2
  reuses free slots in fixed order while damping unused tails.
  The arpeggiator follows key entry order and offers four directions and one
  to four octaves. The [allocator](../src/assignment.rs) gives held notes
  priority in every bank. See [assignment evidence and estimates](keyboard_modes.md#assign-mode).
- [Parts and outputs, pp. 4–5 and 11](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=5).
  Whole, Dual and Split affect voice budgets, hold behavior and routing.
  The [output board](output/circuit_model.md) feeds both channels equally
  in Whole. [Dual and Split](keyboard_modes.md) engage VR2, separate
  patch states and modulation per part.
- [Tape memory, pp. 24–25](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=24).
  Distinguish 64 individual sounds from eight combinations. Keep file
  identifiers, verification and partial bank operations separate from
  synthesis. Service p. 29 shows an FSK adjustment. It does not establish
  the complete bit framing, byte map or checksum.
- [DCB and OC-8, pp. 40–46](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=40).
  MIDI is a host adaptation. The panel's DIN option accepts MIDI realtime
  bytes routed by RackForge. CC119 is the recovered plugin's gate convention.
  Neither demonstrates electrical DIN Sync or DCB interoperability.
