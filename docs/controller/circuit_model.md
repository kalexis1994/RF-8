# JP-8 module controllers and pitch interface

[Verification and bench plan](results.md) · [Controller](../../src/module_controller.rs) · [Pitch](../../src/module_controller/pitch.rs) · [Acquisition](../../src/module_controller/acquisition.rs)

## Signal boundaries

Follow Roland's [system diagram](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=6)
and [board diagrams](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=7).
One module controller drives voices A–D and the other drives E–H.
Each gets a parameter memory, converter, scan clock and 23 storage
capacitors. A separate interface board holds 16 oscillator pitch voltages.
The random LFO waveform has [its own sampling circuit](../lfo/circuit_model.md).

In Whole mode the two controllers receive the same program and the
selected LFO return. RF-8 maintains separate control histories for both
groups. The second LFO rate and delay cells still scan, but the first
controller supplies the common waveform. Each group uses its own depth,
mixer, cutoff, envelope and level commands.

**Control DAC** selects the following paths in the plugin.

| Mode | Module commands | Pitch path |
| --- | --- | --- |
| Direct | Continuous host values and earlier downstream filters | Existing 14-bit conversion without scan latency |
| 14-bit | Two scanned 8-bit controllers | OPH122A, ITS80141 resolution |
| 12-bit | Same module controllers | OPH122, AM6012 resolution |

The 0.21.0 factory bank selects 14-bit. Earlier states without a
Control DAC selection load in Direct. The two scanned modes isolate pitch converter
resolution. They leave the noise board, mixer revision and filter trims
independently selectable. The early PROM and its tuning routine remain
unverified.

## RAM and analog addresses

On the [revised drawing, p. 36](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=36)
IC49 stores nibbles and IC45 assembles the two halves of each word.
IC52 and IC53 count addresses. IC46–48 decode control signals. IC34 and
IC39 buffer the binary weights into RA6. IC26 buffers the R163/R164
divider at TP2. R71 adds 1 kΩ before the common switch inputs. The
three 4051s select the capacitors marked 0.01 µF × 23. Compare the
[earlier controller](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=11).

| Switch | Address 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| IC29 | Open | C39 vibrato | C38 pitch ENV | C41 PWM | C36 cross mod | C42 fine | C37 mix | C40 cutoff |
| IC30 | C48 resonance | C47 VCF ENV | C46 ENV 1 sustain | C50 ENV 2 sustain | C43 rate | C51 delay | C45 HPF | C49 VCF LFO |
| IC28 | C31 key follow | C30 VCA level | C29 ENV 1 A | C33 ENV 1 D | C27 ENV 1 R | C34 ENV 2 A | C28 ENV 2 D | C32 ENV 2 R |

The [panel conversion](../../src/module_controller/panel.rs) treats two
nibbles as one atomic word. The [panel adjustment on p. 25](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=25)
sets the pot supply to 5 V. The drawing shows a nominal 0–5 V panel
data range at TP2. Assume a binary ladder with a 5/256 V step. Most routes round
normalized travel × 255 to get the code. Scale the captured voltage
relative to the active span of each control. See [evidence and exceptions](hardware_evidence.md).
No extra quantizer is applied to the resulting continuous voltage.

- Use the [loaded envelope track](../envelopes/circuit_model.md) before
  conversion and invert the taper after acquisition. This keeps bench
  timing curves in panel coordinates without applying the taper twice.
- Map the 0.05–40 Hz LFO rate in log frequency. Delay is linear in the
  host's seconds. The exact panel encoding still needs verification.
- Reserve code 128 for zero fine tune. Scale below and above center by
  123 and 122 codes respectively. The signed depth controls use magnitude
  plus a separate sign. Manual PWM converts target width to a level
  code. Other PWM modes sample slider position and retain RF-8's
  independent pulse bias. See the [0.22.0 depth curves](modulation_depth.md).
- Range, gates and switch data remain separate. The simulation reserves
  the fourth address bank for switching and assumes a zero bus reference
  on unused slots. It does not reproduce RAM write collisions, the
  physical CPU panel comparison sequence or switch latch delays. Roland
  documents the 2101/5101 timing issue on [p. 38](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=38).

## Pitch conversion

Compare [OPH122, p. 15](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=15),
[the revision list, p. 34](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=34)
and [OPH122A, p. 35](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=35).
Roland specifies the change at serial 171700 and also describes retrofits.
The [tuning addendum](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=39)
gives an 8+6 bit latch sequence and a 10 V span for the later converter.

Apply the [inverse per-core correction](../vco/controller_model.md),
round to the nearest code on a 10 V span, apply optional converter
errors and charge the selected hold. IC25 and IC26 address the two
banks of eight. C31 is marked 0.033 µF. Assume 33 nF for each copy.
The model visits A1, A2, B1, B2 through H2 in order. It applies the
forward oscillator calibration after storage. Pitch bend, LFO, ENV,
fine trim, X-MOD and thermal effects stay downstream. LOW fixes the
second key command before conversion. Notes outside the converter span
retain the plugin's extrapolation. The [IR3109 portamento path](../keyboard_modes.md) now follows the holds.
The complete automatic frequency measurement loop remains separate work.

## Timing and storage

The address waveforms on sheet 36 show three groups of eight apertures.
The following timing values are working assumptions. The scan does not
establish an absolute timebase or the interface firmware schedule.

| Path | Slots | Slot | Track | Revisit | Nominal track RC |
| --- | ---: | ---: | ---: | ---: | ---: |
| Module | 32 | 160 µs | 40 µs | 5.12 ms | 11.8 µs |
| KCV | 16 | 80 µs | 64 µs | 1.28 ms | 5.94 µs |

Use 180 Ω as a switch proxy from the [TI CD4051B table at 10 V, 25 °C](https://www.ti.com/lit/ds/symlink/cd4051b.pdf#page=6).
The original late interface specifies Hitachi HD4051. Its selected parts,
the actual signal dependence and source resistance need measurement.
Default DAC settling time is 1 µs. Leakage and release charge default
to zero. Independent clocks start in phase and carry fractional time
across blocks. The implementation resolves completed slots at the host
sample rate, sampling the command at completion and treating it as
constant over the aperture. It seeds cells on recall or mode selection.

For track duration t, blank interval b, capacitor C, acquisition time
constant r = (Rseries + Ron) C and DAC time constant d, use

```text
A = exp(−t/r)
B = exp(−b/d) d [A − exp(−t/d)] / (r − d)
Vstart = Vheld − Ileak Toff / C
Vnext = Vtarget + A (Vstart − Vtarget) + B (VpreviousDAC − Vtarget) + Qrelease / C
```

At equal poles B becomes exp(−b/d) A t/r. The previous DAC command
approximates the settled source at the start of each slot. Positive
leakage removes charge, positive release charge adds it. Module loads
see the mean off-interval voltage. Pitch uses elapsed hold time for each
core. The scan omits signal-dependent charge injection and sub-sample
motion during tracking. The [converter calibration](../../src/module_controller/converter.rs)
can use measured zero and single-bit readings to recover additive
binary weight errors. Interactions between bits need a full code sweep.

## Downstream filters

R116/C17, R150/C23, R114/C22, R152/C24 and R99/C13 each give an
unloaded 10 ms constant. Scanned vibrato and PWM convert the smoothed voltages to nonlinear
bias currents before applying modulation. They bypass the older depth smoothing.
The mixer, VCF, VCA, envelope and LFO rate/delay circuits retain their
own dynamics.

Tracing the HPF line on sheets 11 and 36 identifies IC22 → R158 (1 kΩ)
→ C35 (10 µF) → LM-31. IC24 → R131 → C19 carries VCF LFO depth.
This corrects the [earlier assignment](../vcf/control_curves.md) for
scanned operation. The [bias calculation](../../build_support/filter_bias.rs)
uses 22 kΩ + 4 × 1 kΩ per high-pass branch and 10 µF × (1 kΩ ∥ 5.5 kΩ)
for an 8.462 ms small-signal response. Direct keeps the earlier 62 kΩ
and 3.548 ms values. A measured corner curve still takes priority.
