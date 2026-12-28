# Jupiter-8 voice assignment evidence

Baseline [RF-8 0.27.0, d5e947c](https://github.com/kalexis1994/RF-8/commit/d5e947ce234b3ef04d66570cb67180357edfbe7f).
The [allocator](../src/assignment.rs) and [regression tests](../src/assignment_tests.rs)
describe the implementation. No public capture located in this review
resolves the three questions below with per-voice observations on an
identified original JP-8.

| Question | Strongest evidence | Implication for RF-8 |
| --- | --- | --- |
| Unison with three held keys | Roland describes the one-, two- and eight-key cases | Keep 3+3+2 in press order provisional. Redistribution on key-up is also open. |
| Solo with overlapping notes | An early unit's owner reports legato. The trigger is derived from a gate edge. | Test pitch changes under one continuous gate against the 0.27.0 attack on every change of winning key. |
| Poly-2 release suppression | A hardware review describes voice reuse. Roland specifies the audible effect. | Determine which slots get reused before fitting a time constant to discarded tails. |

## Unison

The [owner's manual, printed p. 12](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=13)
specifies eight voices for one key in Whole, four per key for two keys
and one per key for eight keys. It describes first-note priority at
capacity. That priority does not specify who gets spare voices when
division is uneven. Nor does the description settle whether lifting a
key immediately repitches its copies, releases them or restarts attacks.

A [discussion about the note-off case](https://www.reddit.com/r/synthesizers/comments/1bnv6u4/jupiter_8_unison_mode/)
includes an account of the Jupiter-4. It supplies no verified JP-8 trace.
The [Legowelt recordings](legowelt_screening.md) lack a documented key
sequence and assignment settings. Summed loudness cannot establish the
number of oscillators at each pitch because their phases drift.

## Solo

Roland specifies low-note priority and describes playing trills.
[Ram, replies 2 and 4, July 2016](https://legacy-forum.arturia.com/index.php?topic=88171.0)
identifies an early instrument bought new and reports legato in Solo
and retriggering in Unison. This is a first-hand observation. The post
does not isolate the transitions onto and off a lower key or give a PROM
revision. A [later discussion](https://www.kvraudio.com/forum/viewtopic.php?start=1710&t=557488)
cites that same account. It supplies no independent confirmation.

On the [module schematic, p. 12](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=12),
TR16A drives node a. This node feeds pin 13 on both IR3R01s and couples
to pin 14 through C58A and C55A. A pitch change alone supplies no new
trigger edge through that path. A brief gate interruption could produce
one. The schematic cannot establish which sequence the CPU sends.
The [trigger coupling estimate](envelopes/circuit_model.md) of 72.6 µs
is neither a measured gate interruption nor a release time.

[TAL's version 1.6.1 notes](https://tal-software.com/products/tal-j-8)
mention a hardware voice mode for Solo and Poly II. Its
[software manual, p. 10](https://admin-api.tal-software.com/downloads/docs/TAL-J-8-UserManual.pdf#page=10)
describes Solo legato. These are useful comparisons with another model.
They do not establish the gate timing of the reference instrument.

## Poly-2

The [owner's manual](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=13)
describes a natural release on the last note or chord and an immediate
end to earlier tails. [MusicTech's Jupiter-8 review](https://musictech.com/reviews/roland-jupiter-8/)
reports preferential reuse of the same oscillators in Poly Mode 2,
audible with portamento between chords. RF-8 0.27.0 took the oldest
free slot in both Poly modes and accelerated both contours on previously
released slots in Poly-2. A reused slot can lose its former pitch even
while its envelope still carries charge. A recording of the old pitch
disappearing cannot by itself identify a separate damping circuit.

The [module inputs](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=12)
include ENV-2 release on LM-38 and ENV-1 release on LM-48. The
[controller schematic, p. 36](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=36)
shows the shared control paths. A transient change to a shared release
voltage and immediate slot reuse are distinguishable hypotheses. The
drawings alone do not show a firmware command sequence.

[Roland's technical specifications](https://support.roland.com/hc/en-us/articles/201945109-JUPITER-8-Technical-Specifications)
give a 1 ms to 10 s release range for both envelopes. The 1% endpoint
and use of the minimum setting for damping are RF-8 conventions.
[Gordon Reid's original Jupiter-8](https://www.soundonsound.com/reviews/arturia-jupiter-8v)
gave roughly 45 seconds at maximum release. That observation has no
specified Poly-2 interruption or common voltage endpoint. Neither source
measures how quickly an interrupted tail falls.

## Implementation in RF-8 0.28.0

[Keyboard modes](keyboard_modes.md#assign-mode) now use continuous-gate
legato in Solo and fixed slot priority in Poly-2. These are testable
interpretations of the reports above. The precise slot order and the
damping time on unused voices still need measurements. Unison retains
the 0.27.0 allocation and trigger rules.

### Software comparison

The 0.27.0 and 0.28.0 Wasm components rendered the same 10,240 stereo
frames per case at 48 kHz in blocks of 128. Each assignment ran in Whole,
Dual and Split with Direct, 14-bit and 12-bit control. The test used
program 11, portamento on at 0.48 travel and ADSR positions of 0, 0.08,
0.32 and 0.77 on both envelopes in both parts. Each event fell 13 frames
into its block. Frames and blocks here start at zero.

| Mode | Comparison across nine cases |
| --- | --- |
| Solo | First change at frame 2061, pressing MIDI 64 while holding 79 |
| Poly-2 | First change at frame 3981, attacking 72, 68 and 63 after releasing both keys |
| Unison | Bit-identical stereo output through the entire test |
| Poly-1 | Bit-identical stereo output through the entire test |

The pattern added a lower chord, released all notes, then struck a
six-note chord. The comparison checks software behavior only. It cannot
validate the slot order, gate or release timing of a physical JP-8.

## Captures that would distinguish the models

Record serial number, PROM revision, controller revision, tuning state,
key source and patch settings. Use normal operation, Whole, one VCO,
no hold, no arpeggiator, no modulation and envelope tracking off.
Use key names with C4 = MIDI 60. The timings below are proposed stimuli.

1. **Unison** — add G4, C4 and E4 at 500 ms intervals. Lift C4, then E4.
   Repeat with the same pitches in reverse order. Record each voice's
   gate and pitch across both edges. Compare counts by pitch, physical
   slot and strike order. Repeat with five held keys and in a four-slot
   Split section. The [test LEDs, p. 24](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=24)
   indicate gate activity in normal mode. Eight lit LEDs alone cannot
   distinguish 3+3+2 from another distribution. Test mode changes Poly-1
   assignment and is unsuitable as a normal-mode baseline.
2. **Solo** — hold G4 past a short decay into low sustain. Press C4,
   release C4, then release G4. Repeat with a higher intervening key and
   with separated strikes as controls. Compare pitch, TR16 gate, pin 14,
   TP8 (ENV-1) and TP7 (ENV-2) on a common clock. Check for an edge
   and a new rise separately on descent and return. Use the
   [service reference points, adjustment 20](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=28).
3. **Poly-2** — compare Poly-1 and Poly-2 with long release. Play two
   separated single notes with glide to identify slot reuse. Next drop
   from a released three-note chord to one new key. Track the old slots
   that get no new attack. Compare against uninterrupted release at
   the same settings. Record the new gate, old gates, release controls
   and TP7/TP8. Measure latency from the new gate to the change of slope,
   then time to 10% and 1% of the pre-interruption voltage above baseline.
   If a threshold falls below the noise floor, report an upper bound on
   residual level instead of a crossing time. Repeat with glide off.
