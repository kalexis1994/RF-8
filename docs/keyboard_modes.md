# JP-8 keyboard modes and signal routing

## Evidence and scope

The [owner's manual, printed pp. 11–14](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=12)
describes the playing rules. The [Roland specifications](https://support.roland.com/hc/en-us/articles/201945109-JUPITER-8-Technical-Specifications)
list the panel switches and physical outputs. Control locations follow
the [panel photographs](front_panel_study.md). RF-8 uses one incoming
MIDI keyboard. It does not require a separate MIDI channel per part.

| Mode | Upper A–D | Lower E–H | Arpeggiator | Hold |
| --- | --- | --- | --- | --- |
| Whole | One eight-voice pool using Upper | Same patch and LFO | Entire keyboard | Either key or pedal holds all |
| Dual | Four voices | Same four notes, separate sound | Both layers | Either key or pedal holds both |
| Split | From the split note upward | Below the split note | Lower only | Separate keys, pedal on Lower |

The 61-note boundary selector covers MIDI 36–96. C4 (60) leaves two
octaves below the division. The miniature keyboard replaces holding
SPLIT and playing a note on the original instrument. A boundary edit
affects subsequent strikes. A release still reaches the old assignment.
The panel hold keys and CC64 combine as gates. The mechanical pedal's
interaction with a latched button is simplified.

[Allocation](../src/keyboard.rs) keeps the existing RF-8 Whole-mode
stealing policy for compatibility. Each four-note pool gives held keys
priority. A fifth strike does not displace four held keys. Pedal-only
notes can be reassigned. Dual takes a matched pair even when the release
times differ. This models normal polyphonic playing. Solo, Unison and
the separate Poly-2 release policy are outside this revision.

## Two controller boards

The [metadata compiler](../build.rs) pairs each of 39 synthesis controls
with an independently automatable Lower parameter. The lower board
receives a [projection](../src/parameters.rs) of this buffer in Dual
and Split. Both boards retain their own analog history. They share
master tuning, output circuitry, bender and performance controls.
Each part has a separate LFO, delay trigger, noise input and modulation
path. One [pitch scanner](../src/module_controller/pitch.rs) still scans
16 destinations, using the correct part for each converter command.

The two patch selectors address the factory bank in row-major order.
Selecting a patch changes only its synthesis settings. A value of −1
means the original address is unknown. The global host selector recalls
a complete setup. WRITE stores both edited sounds, keyboard mode,
boundary and performance settings. A–H recall the first eight user
setups. This extends the original patch-number pairs to snapshots, so
a recalled setup does not depend on subsequent library changes.

State v17 keeps indices 0–77 intact, appends nine common controls at
78–86, then the 39 Lower controls at 87–125. The snapshot is 508 bytes.
Older states start in Whole and copy their migrated sound into both
buffers. As before, the live pad and bender return to rest.

## Polyphonic portamento

[OPH122A, sheet 35](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=35)
shows the buffered pitch holds, R85 (56 kΩ), R84 (560 Ω), C37 (240 pF)
and the first IR3109 cell with C41. The [glide model](../src/oscillator/portamento.rs)
keeps one voltage per core, following the pitch DAC and preceding bend,
fine tuning and modulation. A fixed LOW oscillator therefore does not
track the played note. Each voice glides from its own previous voltage.
Its first assignment seeds the memory. A rotating allocator may play
several notes before it revisits a voice.

For a constant command over one sample, let e be target minus present
voltage. A differential-pair approximation gives an error scale
S = 2 × 25.7 mV × (56000 + 560) / 560. Integrating the saturating
current gives e(next) = S asinh(sinh(e/S) exp(−dt/τ)).
Off and zero travel bypass the lag. Upper Only bypasses Lower in Split.
The exponential time law τ = 2 ms × 500^travel is an estimate. The
capacitor current, end stops, C37 feed-forward and controller offset
need bench measurements. The time dial shows panel units.

## Balance and output

[OPH126, sheet 19](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=19)
shows the two IC1 sums, VR2 (50 kΩ AC), R21/R22 (2.2 kΩ), TR3–TR6 and
the loaded VR1 tracks. Whole retains the [common node](output/circuit_model.md).
Dual and Split route the separate wipers through TR3/TR6. Each gang
sees the VR1 track and 68 kΩ phones branch. The VR1 wiper sees two
68 kΩ inputs in parallel. The complementary tapers assume 85% of
open-circuit travel at center. The actual taper and FET resistance
remain unmeasured.

The [output circuit](../src/output_stage.rs) sums the two VR1 wipers
for Mix and the two tops for Phones. Line and balanced XLR retain
independent driver, inverter, coupling and decimator states. RF-8 maps
Lower to left and Upper to right. A mono host averages the two returns.
The optional residual noise reference remains common.

## Verification

[Regression tests](../src/part_tests.rs) cover paired allocation, split
edges, moved boundaries, hold, clock isolation, recall, balance endpoints,
mono summing and block boundaries. A second strike on all eight voices
checks Upper Only against Off and On at the audio outputs in Direct,
14-bit and 12-bit operation. The glide unit test compares 44.1 and 96 kHz.
To calibrate, capture one-octave and three-octave KCV transitions on a
reused voice, then sweep VR2 under a known line load on both part outputs.
