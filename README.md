# RF-8

An eight-voice RackForge instrument inspired by the Roland Jupiter-8. This is
a new Rust implementation. Version 0.41.0 reads states v1 through v20 and writes v20.

## Artwork

Open the [editable three-page artwork](artwork/rf-8.svg) in Inkscape 1.4 or later.
The splash, icon and banner share the PLAY wordmark, hardware symbols and key colors.
Use the Pages tool to select the artwork and export the page at 96 dpi as an
8-bit RGB PNG into [package/branding](package/branding). Keep the default page
dimensions and use Arial for the panel legends. The PNG files ship with the plugin.

## Hardware controls

The [controller map and SMALL guide](docs/controller_layout.md) lists the
three control rows, three switch banks and two step pairs. SMALL opens on
the VCF. Buttons 2 and 3 move between the twelve sections. Press MENU for
programs, presets, TUNE and the full controls. The package uses RackForge
parameter schema 3.

## Play

The [64 reconstructed programs](docs/factory_programs.md) follow the Jupiter-8
panel addresses 11–88. Select a program by name or patch number. Start with
**11 Neg Sync**, **31 Lo Strings** or **35 Lo Brass**. The panel exposes
131 parameters across ten schema pages, including a momentary **TUNE** key
and a read-only [Computune](docs/vco/computune.md) indicator.

The [32 additional programs](docs/sound_sets.md) bring the total to **96**.
Search **Radio Icons**, **Screen Icons**, **Patch Workshop** or **Modern Jupiter**
by bank or title. Select **D3 JP PWM Brass** for the [Roland Cloud A3 recreation](docs/modern_jupiter.md).
Use A1–D8 from either part selector to layer or split sounds.

A fresh instance scans all 16 oscillators twice. An early MIDI note completes
startup immediately. Press **TUNE** beside **Master Tune** for a single
muted pass. Follow A1 through H2 on the eight patch lamps. Release the keys
before tuning and play again once the lamps return to the patch. To hear
a correction, set **Warm-up** above zero in **More**, let audio run for a
few minutes and press **TUNE**. Factory settings start at thermal equilibrium.

The [PLAY panel](docs/front_panel_study.md) starts on **VCF / VCA**. Tap a colored
key to change sections. With a tab focused, use Left or Right to step through
sections, or Home and End to jump to the first or last one.

| Tab | Controls |
| --- | --- |
| LFO / MOD | LFO, oscillator pitch modulation and PWM |
| VCO | Both oscillators, sync and cross modulation |
| VCF / VCA | Mixer, high-pass filter, low-pass filter and amplifier |
| ENV | Both envelopes |
| ARP / TUNE | Master volume, part balance, tuning and arpeggiator |
| BENDER | Pitch lever, modulation pad and routing |
| KEYS | Portamento, voice assignment, holds, key modes, part patches and split point |
| MORE | Calibration, board variants, output settings and pulse bias |

Program selection and both part buttons stay in reach while you edit.
In Split, tap the keyboard to set the first Upper note. Tap **−** or **+**
to fine-tune the boundary by one semitone. Switching pages releases a held
lever or momentary pad. **Pad Hold** remains latched until you turn it off.

Use the ivory keys for two-digit factory addresses, e.g. **3** then **5**.
Escape cancels the first digit. The host program selector also supports search.

**WRITE** opens RackForge's save dialog. Save a new snapshot of the panel
or replace the selected user program. Slots 01–08 light the A–H keys.
The selector also reaches user programs 09–64. Factory programs stay
read-only. The A–H keys recall whole setups, including both edited parts.
User programs live in the host library, separate from the current patch state.

Drag a rotary control up or down. Hold Shift when starting the drag for
fine movement. You can also click a waveform symbol, VCO-1 range or
three-way switch legend. VCO-2 covers ±24 semitones with separate fine
tuning in cents. **Source Mix** blends VCO-1 into VCO-2. The adjacent
HPF precedes the resonant VCF.

The PWM slider controls manual pulse width in **Manual** and modulation
depth in **LFO** or **ENV-1**. The two values persist independently when
switching sources. The manual scale runs from square to narrow pulse.
**Pulse bias** exposes the entire underlying width parameter, including
values beyond the printed slider range.

Drag the faders vertically, click a slot to jump, or use the arrow keys
after focusing a control. Press Space on a switch. ENV MOD has a center
zero to preserve negative RF-8 depths. The VCF keyboard control spans
0–120% and the VCA LFO selector has four positions. Switches and
program selection track RackForge updates. The display shows a single address in Whole and
both addresses in Dual or Split, Lower first.

## Assign mode

The four ivory keys beside Hold apply to the entire keyboard. Try a long
release with **31 Lo Strings** to hear the difference between the two Poly keys.

| Key | Playing behavior |
| --- | --- |
| Solo | The lowest note wins. Overlap notes to play legato without restarting the envelopes. |
| Unison | All available voices follow the chord, spreading out as you add notes and stacking again as you lift them. |
| Poly-1 | Each key gets its own release. This is the power-on setting. |
| Poly-2 | Reuse voices for chord glides. A new attack quickly damps unused tails in that section. |

In the last three modes, the first eight held keys in Whole or four per
part have priority. Turn on **Arp** to select Poly-2, then press another
assignment key to override it. The [playing rules and calibration notes](docs/keyboard_modes.md#assign-mode)
cover voicing, sustain and release timing.

## Dual and Split

Press **Dual** for four layered notes or **Split** for four voices on
each side of the keyboard. For example, select **31 Lo Strings** under
Lower Patch and **35 Lo Brass** under Upper Patch. Select **Lower** or
**Upper** under Panel Mode to edit that sound. The ivory number keys
now load a patch into the selected part. The main program browser
recalls an entire setup, including its keyboard mode.

Click or drag across **Split Point** to set the first Upper note.
The arrow keys move by semitones, or by octaves with Shift. The initial
boundary is C4 (MIDI 60). In Split the arpeggiator and CC64 operate on
Lower. The two Hold buttons work separately. In Whole and Dual either
button holds the entire keyboard.

Turn **Balance** toward Lower or Upper, or double-click it to center.
Whole bypasses this control. Mix and Phones sum the parts. Choose Line
or XLR in More for Lower on the left and Upper on the right.

**Portamento** follows the previous pitch of each physical voice.
Select **Poly-2**, turn portamento **On** and raise **Time**. Play a triad
from low to high, lift all three keys, then play the same shape higher up
in the same order. Each voice glides from its own earlier note. With
**Solo**, hold a key, tap a lower one and release it. Both changes share
one envelope attack. **Upper Only** confines glide to Upper in Split.
See the [routing, circuit assumptions and validation](docs/keyboard_modes.md).

Turn on the arpeggiator and choose DIN to wait for MIDI Start and Clock.
On a host that filters realtime
messages, switch Clock to Local or send alternating CC119 values at 127 and 0
in CC119 mode. Send note-ons before the first step. CC1 adds vibrato, CC64
operates the hold pedal. **Rate** controls the local clock only.
CC119 supplies both edges and bypasses **Division**.

## Performance controls

Double-click **Master Tune** to return to 440 Hz. Drag the bender horizontally
or hold Left or Right while focused. Shift reduces keyboard travel to a
quarter. The lever springs back on release. The two pitch switches route
bend independently to the oscillators. VCO bend defaults to ±2 semitones
and can reach ±12. VCF bend has an independent depth and switch.

Hold the pale **LFO Modulation** pad with a pointer or Space. The pad,
**Hold** and CC80 share a gate. Each destination has a switch and fader.
The pad and bender return to rest on recall. State v16 appends the bender,
depths, routing switches and momentary pad at indices 69–77. Earlier
states retain their MIDI bend range and pad routing.

Each voice mixes two oscillators before a high-pass and a resonant four-stage
filter with selectable outputs. Envelope II drives amplitude. The filter
can follow either envelope.

## Module controllers and pitch DAC

Choose **VCO 1 + 2 → Control DAC**. Start with **14-bit** for the later
interface or **12-bit** for the earlier pitch resolution. Both scan
23 analog controls per four voices through an 8-bit converter. Play
repeated notes and automate cutoff, mix or cross modulation to compare
the held voltages with **Direct**, the 0.19.0 path. A note can start
before its pitch slot updates. The scanned HPF also uses a revised
load and may remove more bass at the same setting.

Version 0.22.1 corrects the [manual PWM endpoint and checks the vibrato range](docs/controller/service_sweep.md).
The scanned modes use [nonlinear modulation depth and one-sided PWM](docs/controller/modulation_depth.md).
With a pulse selected, start at 50% width and increase LFO PWM depth.
The sweep moves toward narrower pulses. During LFO delay its center
already shifts. Direct retains bipolar PWM. Existing scanned patches
can sound different at the same stored values.

State v15 appends Control DAC at index 68. The new bank selects the
14-bit interface. States before v15 start in Direct. Patch memory keeps the original slider values.
Scan timings and the switch resistance are estimates. Native calibration
can replace these estimates and supply converter weights and individual hold currents.
See [hardware evidence](docs/controller/hardware_evidence.md).

[Controller circuits and assumptions](docs/controller/circuit_model.md) ·
[Tests and bench plan](docs/controller/results.md)

## Oscillator model

Try **14 Sync Sweep** for VCO-1 resetting VCO-2. For slow cross modulation,
select VCO-2 Low, set its range and fine controls to zero, disable sync,
select Pulse and listen to VCO-1 while raising Cross Modulation. The LOW
base defaults to an estimated 7.87 Hz at 8′ and A440. Vibrato now reaches
±12 semitones. Existing programs retain their parameter
values and can sound different with the revised oscillator model.

To audition the optional oscillator model, try **Warm-up** at 10 °C,
**Spread** at 3 cents and **Flyback** at 0.77 µs in the VCO section. These
are experimental settings. Hold a chord or repeat one note across voices
to hear the offsets. Warm-up progresses during audio processing, including
silence. All three controls default to zero for existing and factory programs.

[Thermal model, tuning spread and flyback](docs/vco/thermal_and_reset.md) ·
[Voice board derivation](docs/vco/circuit_model.md) ·
[Controller and tuning](docs/vco/controller_model.md) ·
[Measurements and limits](docs/vco/refinement_results.md) ·
[Public projects](docs/vco/public_projects.md)

## Noise generator

In **VCO 1 + 2**, select **Noise** on VCO-2 and move the mixer towards
VCO-2. Open the filter and switch between **Normal** and **Low**.
Each group of four voices shares one continuously running noise generator.

**Noise Board** selects the circuit independently of VCF calibration.
**Late** uses the BA662 gain loop. LOW darkens the audio and the sample
and hold input together. **Early** uses the manually trimmed TL082.
LOW selects a separate inverter while sample and hold keeps receiving
white noise. To hear the modulation alone, select a pitched waveform on
VCO-1, move the mixer fully towards it and try S&H with vibrato.

**E–H Noise Board** defaults to **Follow**, which uses the same revision
for both groups. Select **Early** or **Late** here to override the second
group alone. Hold four notes and play a fifth to compare the controllers.
The common sample and hold still listens to the first group.

Factory programs and states v1–v9 select Late. State v10 retains its
board choice. All older states load with Follow. The revised BA662
feedback changes LOW noise and sample and hold on Late boards.

[Controller schematics and assumptions](docs/noise/circuit_model.md) ·
[Hardware evidence and calibration](docs/noise/hardware_evidence.md) ·
[TP4 simulation and measurements still needed](docs/noise/results.md)

## Source mixer

In **VCO 1 + 2**, **Balance** moves from VCO-1 to VCO-2. To hear the
center level, set both oscillators to Saw at the same pitch, disable
cross-modulation and sync, then move Balance from zero to 0.5. Detune
VCO-2 slightly to hear the effect of changing phase.

**Mixer Board** selects the level circuit. **Late** gives nearly equal
contributions at noon. **Early** favors VCO-1 at the same setting.
**Match Noise** follows the two noise board selections and applies
Roland's R21 modification to the older controller in a mixed pair.
Use this mode to model an instrument with one replacement board.

Version 0.17.0 accounts for selector resistance, integrates the BA662
current during saw resets and limits the rate of change at IC24.
State v12 keeps the Balance index and range. Earlier patches and factory
programs use Late. Level, timbre, noise loading and filter drive can
change at the same settings. Check output levels before comparing patches.

[Source mixer circuit](docs/mixer/circuit_model.md) ·
[Service levels and unison comparisons](docs/mixer/results.md)

## Filter model

In **HPF + VCF**, **VCF calibration** selects the two service setups.
**Late** retains the 0.6.0 calibration for existing states and factory
programs. **Early** has a narrower panel sweep, a lower resonance trim
and deeper filter LFO modulation. It changes the filter only. State v5 adds **VCF spread** at
index 46. Raise it to hear small, repeatable differences across voices.
It defaults to zero. The HPF and intermediate resonance curves have
changed, so older sounds can differ even with spread at zero.

The high-pass slider opens fully at zero. The
resonance loop always listens to pole four. Changing slope switches the
listening point without clearing the filter. The hardware settings use poles
two and four. The software extension at 18 dB/octave taps pole three.

For a comparison, load **36 Hi Brass**, set filter envelope depth, LFO depth and key follow to zero,
raise resonance and sweep cutoff slowly on a sustained note. Switch between
the two calibrations and slopes. At full panel resonance a sharp edge rings and dies away.
The service oscillation trim is available to the Rust test harness.

[Control curves, distortion and voice spread](docs/vcf/control_curves.md) ·
[Hardware evidence and early calibration](docs/vcf/hardware_evidence.md) ·
[Filter circuit and sources](docs/vcf/circuit_model.md) ·
[Calibration and measured simulation results](docs/vcf/results.md)

## LFO and modulation

In **Modulator**, set **LFO Hz** from 0.05 to 40 Hz and choose sine,
descending ramp, square or sample and hold. One free-running oscillator
drives all eight voices in Whole mode. The random tap samples the upper
controller noise even while a different waveform is selected. On the Late board,
the VCO-2 range changes that noise source.

Try **81 Clarinet** with a 5 Hz sine, 0.3 semitones of vibrato and **LFO Delay (s)**
at 1. Hold a chord and add a note. Modulation begins near one second and
grows with the same phase across the chord. Release all keys and the
sustain pedal before starting a new delayed phrase. A delay of zero
keeps the LFO continuous.

States v1–v7 load with no delay. Waveform curvature, the timing of edges
and the random sequence have changed. Expect some older patches to sound
different at the same settings.

[LFO circuit and assumptions](docs/lfo/circuit_model.md) ·
[Calibration and verification](docs/lfo/results.md)

### Auxiliary LFO pad

Press CC80 (64–127) for momentary modulation, or enable **Pad Hold** on
the **LFO Pad** page. Return CC80 below 64 and turn off Pad Hold to release.
Both use the same rise circuit. CC1 keeps its previous vibrato behavior.

Try **36 Hi Brass**, square LFO at 3 Hz, **LFO Delay** at 4 s, **VCO Depth**
at 0.1 and **VCF Depth** at 0.15. Hold a note and use the pad. Its
modulation starts independently of the programmed delay and goes to both
oscillators and the filter. The two depths can each be set to zero.
**Rise (s)** adds up to 1.10 s to the pad's 7.26 ms time constant.

**Circuit** uses nominal parts. **Reid JP-8** fits the pitch extrema
reported for one original instrument at full pad depth. The pad is
initially off for states v1–v8. Rate and delay edits settle faster and
the random waveform now samples on the falling comparator edge.

[Original instrument evidence and pad model](docs/lfo/hardware_evidence.md)

## Envelopes

Each of the eight voices has two IR3R01 models. **Polarity** reverses
Env I at the pitch, PWM and filter inputs. The filter can also take Env II.
Env II always controls the amplifier. Each **Key Follow** switch shortens
attack, decay and release as you move up the keyboard. Try holding a chord
on **31 Lo Strings** and switching Env II tracking on and off.

Older patches open with normal polarity and tracking off. The new slider
law, attack curvature and retained charge on voice reuse change the sound
even when the saved values match. Version 0.11.0 uses a nominal 5 s maximum
attack. The 6 s service setup is available through the native Rust API.

[Envelope circuit and sources](docs/envelopes/circuit_model.md) ·
[Timing predictions, verification and calibration](docs/envelopes/results.md)

## Amplifier model

In **Env II · VCA**, **VCA Level** controls the envelope gain of each
voice. **Volume** remains the master gain. **VCA LFO Mod** selects Off,
1, 2 or 3. Try a sustained note with a square LFO at 4 Hz and vibrato,
PWM and filter modulation set to zero to isolate the tremolo.

States v1–v5 load with full VCA level and tremolo off. The nonlinear
gain curve, control timing and placement before the decimator can
change the sound of older patches. The native calibration API supports
independent level and balance trims on all eight voices. Version 0.10.0
models the two control boards independently. The updated pedal bias
and LFO diode affect intermediate levels and tremolo depth.

[Control board measurements and limits](docs/vca/hardware_evidence.md) ·
[Amplifier circuit and assumptions](docs/vca/circuit_model.md) ·
[TP6 calibration, distortion and verification](docs/vca/results.md)

## Audio Output

**Volume** now sits in **Audio Output** and keeps its parameter ID and
index. Choose **Output Jack** to hear one of four paths.

| Jack | Signal | Receiver setting |
| --- | --- | --- |
| Mix | Sum of both volume wipers, default | Line kΩ, 1–100 |
| Line | Upper or Lower unbalanced output in Whole | Line kΩ, 1–100 |
| XLR | Differential balanced output with coupling capacitors | XLR Ω, 600–100,000 |
| Phones | Headphone amplifier with both earpieces connected | Phones Ω, 8–600 per ear |

**Line Pad** selects the nominal 0 or −20 dB position for Mix and Line.
**Phones Level** selects Low, Medium or High. These settings model
electrical loads and do not change the computer's hardware volume.
The original phones amplifier taps the signal before the wiper. RF-8
also applies Volume to the digital phones monitor so zero always mutes.

State v13 appends indices 61–66. Older programs start with Mix, 0 dB,
Medium, 10 kΩ line, 600 Ω XLR and 8 Ω phones. The loaded volume law
changes intermediate levels. Match playback levels when comparing
versions. Whole mode is mono with Stereo width at Original.

[D1 Jupiter Glide](docs/jupiter_glide.md) retains the long ENV-1 pitch sweep.
Version 0.39 brings up the sweeping saw and increases the pulse width
modulation rate and depth. All voices start with the filter coupling capacitors
charged to an estimate of the free-running mixer bias. Recall D1 to hear
the revised settings in an existing session.

[D2 Jupiter Str](docs/jupiter_strings.md) uses two 8-foot oscillators with
a 19-cent offset, slow ENV-2 attack and PWM near 5 Hz in 0.40. Recall D2
to hear the revised preset in an existing session.

[D3 JP PWM Brass](docs/jp_pwm_brass.md) uses a longer ENV-1 decay in 0.41
to keep the pulse and filter sweep moving after the initial attack.
Recall D3 to hear the revised settings in an existing session.

**More → Audio Output → Stereo width** controls an optional stage after
the Mix jack. Set it to **Original** (zero) to hear the dry instrument.
The eight [Modern Jupiter](docs/modern_jupiter.md) programs recall individual
widths. The other 88 programs, mono output, Line, XLR and Phones stay dry
by default. A part-only recall keeps the full program's width.
[Glide measurements and stereo routing](docs/jupiter_glide.md) describe the
signal path. State v19 adds Stereo width at index 129. The two reserved
words at 127 and 128 remain zero for the live Computune controls.
Loading v1–v18 restores the saved voices with zero width.

State v20 adds **Stereo echo** at index 130 in the same output controls
in PLAY and SMALL. Only D1 starts with echo enabled. This optional
506 ms repeat and its early reflections feed the stereo difference
channel. Set echo to **Off** to keep just the short taps. Width at
**Original** bypasses both. Earlier states load with echo off.

State v14 adds **Output Noise** at index 67. **Lynx ref** approximates
one owner's recording-chain noise on Mix and XLR. Use 12 kΩ and 0 dB
for Mix or 24000 Ω for XLR to reproduce the reference loads. Volume at
zero still mutes. Factory programs and migrated states start with **Off**.
The voice output now models IC29 slew and voltage limits before summing.

[Hardware evidence and 0.19.0 tests](docs/output/hardware_evidence.md) ·
[Output schematic and assumptions](docs/output/circuit_model.md) ·
[Connector response and tests](docs/output/results.md)

## Build and verify

Use Rust 1.98.0 with the wasm32-unknown-unknown target and a sibling checkout
of [RackForge](https://github.com/kalexis1994/rackforge) at `../rackforge`.
Development used host revision `269d7b42`. The SDK is a path dependency.
Make the native linker for your Rust toolchain available on PATH.

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.127 --locked
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo test --locked --examples
cargo fmt --manifest-path plugin-ui/Cargo.toml --check
cargo clippy --locked --manifest-path plugin-ui/Cargo.toml --target-dir target --all-targets -- -D warnings
cargo test --locked --manifest-path plugin-ui/Cargo.toml --target-dir target
node --test plugin-ui/tests/*.mjs
./tools/build.ps1
rackforge-core inspect package
rackforge-core smoke package --preset jp-35
rackforge-core stress package --preset jp-35 --voices 8 --frames 128 --blocks 1000
rackforge-store pack package RF-8-0.41.0.rfplugin
```

The build script produces the audio component in `package/component.wasm`
and the separate [Rust panel](plugin-ui/src/lib.rs) in `package/web/app_bg.wasm`
with its generated JavaScript loader. Node 22 or later runs the bridge tests. The last four commands use RackForge's binaries.
Choose an unused destination when packing. No SDK checkout is needed to
play a built package.

## Code map

- [RackForge adapter](src/lib.rs) handles automation, state and audio buffers.
- [Keyboard](src/keyboard.rs) defines zones. [Assignment](src/assignment.rs) distributes voices. [MIDI](src/performance/midi.rs) routes keys, pedal and clock. The
  [arpeggiator](src/arpeggiator.rs) owns key order, transport and gate timing.
- [LFO](src/lfo.rs) runs the common clock, waveform selection, delay
  and modulation paths, independently for each active part.
- [Module controllers](src/module_controller.rs) scan the two banks of
  panel controls. The [pitch interface](src/module_controller/pitch.rs)
  drives the sixteen oscillator holds.
- [Voice](src/voice.rs) connects the [oscillators](src/oscillator.rs),
  [source mixer](src/mixer.rs), [envelopes](src/envelope.rs), [filter](src/filter.rs) and [amplifier](src/amplifier.rs).
- [Audio output](src/output_stage.rs) sums the two four-voice groups,
  drives the loaded connectors and decimates the selected monitor.
- [Parameter metadata](package/metadata/parameters.json) defines parameter
  IDs, indices, ranges and defaults. [Panel positions](programs/factory.csv)
  feed a [Rust translator](build_support/factory.rs). The [build script](build.rs)
  checks the program order, identifiers and ranges before emitting constants.
- [Panel](package/web/play.html) uses the host's program list and parameter
  schema. Browser code only handles presentation and the RackForge UI protocol.

## Validation boundary

The [preserved integration test](integration/rackforge-core/rf8_midi_clock.rs)
targets RackForge's MIDI clock ingress worktree. Copy it into the compatible
host's `crates/rackforge-core/tests/`, set `RF8_CLOCK_PACKAGE` to an absolute
unpacked package path and run
`cargo test -p rackforge-core --test rf8_midi_clock -- --ignored`.
Some host revisions lack the required clock routing API.

The engine models two parts on a common MIDI keyboard. Analog transfer
curves need hardware validation. Live cassette import remains outside its scope. The offline cassette inspector
supports one documented transfer format.
See [research sources](docs/reference_library.md), [circuit analysis](docs/circuit_analysis.md)
and [validation plan](docs/validation_plan.md).
