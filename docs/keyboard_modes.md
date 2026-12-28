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

## Assign mode

The [manual, printed p. 12](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=13)
describes a common selector for all three keyboard modes. Poly-1 starts
at power-on. Enabling the arpeggiator selects Poly-2 once. Choosing
another assignment while it runs keeps key order, gate and clock position.
RF-8 keeps the selected mode on exit. The exit policy is an assumption.

[Keyboard routing](../src/keyboard.rs) separates physical presses from
sustained notes and arpeggiator steps. [Assignment](../src/assignment.rs)
treats A/E through D/H as paired slots in Dual, even when their releases
differ. Split has independent lists. The following rules apply per pool.

- **Solo** uses one slot with low-note priority. Higher keys stay in
  memory. In RF-8 0.28.0 the first key opens a gate on A, E or both.
  Pressing a lower key and returning to the next held key change pitch
  and envelope key follow under that gate. Both contours retain phase
  and charge. The LFO delay keeps running. Hold extends the phrase.
  Closing the final gate allows the next strike to start a fresh attack
  even if the previous release is unfinished. Arpeggiator steps close
  the gate between strikes.
- **Unison** uses all available slots. With one, two or eight keys in
  Whole, this gives eight, four or one voice per key. RF-8 divides
  uneven chords as evenly as possible and gives the remainder to earlier
  presses. Three notes get 3+3+2 in Whole or 2+1+1 in each Dual layer.
  Unchanged copies keep their gates, pitch memories and envelopes.
  Reassigned copies retrigger from existing capacitor charge. Each VCO
  retains its own tuning, drift and phase. There is no extra spread or
  automatic gain compensation.
- **Poly-1** lets released notes ring. A new key uses the oldest free
  slot by original attack order, including voices still in release.
- **Poly-2** reuses the first available slot in physical order. RF-8
  scans A–H in Whole, A–D and E–H separately in Split and A/E through
  D/H in Dual. This order is a model choice. Held notes retain their
  slots. A repeated strike on a latched key retriggers its own slot.
  A reused voice starts a new attack from residual charge. Unused
  released voices in the same section switch to the minimum release
  of both [IR3R01 models](envelopes/circuit_model.md), nominally 1 ms
  to 1% before trim and key follow. Rejected notes leave tails alone.

Unison and both Poly modes protect physically held keys. The ninth key
in Whole or fifth in a four-slot pool must be struck again after a slot
opens. RF-8 allows the oldest pedal-only note to give way. A mode change
redistributes admitted notes, retaining the earliest ones if leaving
Solo with more keys held than fit.

The manual does not specify the remainder order, the Solo trigger pulse
policy, chord detection or the electrical time constant of Poly-2 damping.
The [hardware evidence and capture plan](assignment_evidence.md)
covers the early Solo legato report, evidence for Poly-2 reuse and
the missing per-voice measurements for Unison.
The [regression tests](../src/assignment_tests.rs) check these model
choices and block-independent rendering.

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
78–86, then the 39 Lower controls at 87–125. State v18 adds assign-mode at
126 for a total of 512 bytes. States through v16 start in Whole and
copy their sound into both buffers. States through v17 select Poly-1
unless the arpeggiator is enabled, in which case they select Poly-2.
Newer snapshots retain an explicit override. The live pad and bender
return to rest.

## Polyphonic portamento

[OPH122A, sheet 35](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=35)
shows the buffered pitch holds, R85 (56 kΩ), R84 (560 Ω), C37 (240 pF)
and the first IR3109 cell with C41. The [glide model](../src/oscillator/portamento.rs)
keeps one voltage per core, following the pitch DAC and preceding bend,
fine tuning and modulation. A fixed LOW oscillator therefore does not
track the played note. Each voice glides from its own previous voltage.
Its first assignment seeds the memory. Poly-1 can play several notes
before revisiting a voice. Poly-2 uses the same priority with glide on
or off. For example, after releasing G4, C4 and E4 on slots A, B and C,
playing G5, C5 and E5 in that order raises each voice by an octave.
Reversing the second chord's entry order changes the destinations.
Assignment uses MIDI event order without a chord detection window or
pitch sorting. If a glide reverses mid-flight, its new starting point
is the instantaneous capacitor voltage.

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

[Articulation tests](../src/envelope/articulation_tests.rs) inspect both
contours at gate and key transitions. [Glide tests](../src/oscillator/portamento/assignment_tests.rs)
inspect the two core voltages per voice during chord changes in Direct,
14-bit and 12-bit modes. [Part tests](../src/part_tests.rs) cover paired allocation, split
edges, moved boundaries, hold, clock isolation, recall, balance endpoints,
mono summing and block boundaries. A second strike on all eight voices
checks Upper Only against Off and On at the audio outputs in Direct,
14-bit and 12-bit operation. The glide unit test compares 44.1 and 96 kHz.
To calibrate, capture one-octave and three-octave KCV transitions on a
reused voice, then sweep VR2 under a known line load on both part outputs.
