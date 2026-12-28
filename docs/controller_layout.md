# RF-8 controllers and SMALL

RackForge reads [control-layout.json](../package/metadata/control-layout.json)
from the installed instrument. It matches slots to the controller's input
declarations. A learned link or a personal map takes priority. No fixed MIDI
channel, CC translation or controller driver is required inside the DSP.

## Continuous controls

| Slot | Row 1 | Row 2 | Row 3 |
| --- | --- | --- | --- |
| 1 | ENV 2 attack | Pulse width | ENV 1 attack |
| 2 | ENV 2 decay | Source mix | ENV 1 decay |
| 3 | ENV 2 sustain | Cross modulation | ENV 1 sustain |
| 4 | ENV 2 release | Filter envelope depth | ENV 1 release |
| 5 | Cutoff | Filter LFO depth | High-pass cutoff |
| 6 | Resonance | Keyboard tracking | PWM depth |
| 7 | LFO rate | LFO delay | VCO 2 fine |
| 8 | Vibrato | VCA level | Portamento time |

Row 1 follows the RF-106 envelope, filter and LFO convention. ENV 2 drives
the amplifier. Row 2 uses the two original oscillator controls in the slots
that RF-106 uses for sub and noise. RF-8 has no independent sub or noise
level, so it does not claim those semantic roles. The 15 published roles
include the plugin's volume. RackForge retains its master controls.
CC 1, pitch bend and sustain stay on the existing performance path.

The three rows target the main sound in Whole and the upper part in Dual
or Split. Selecting Lower on the web panel changes which lanes are visible.
It never redirects a physical link. For a dedicated lower bank use the
lower parameter IDs in MIDI Learn. The controller determines the available
rows and Fn layers. Manual pulse width and modulation depth have separate
slots so changing PWM source preserves both values.

## Switches and steps

| Slot | Bank 1 | Bank 2 | Bank 3 |
| --- | --- | --- | --- |
| 1 | VCO 1 wave | LFO wave | Arpeggiator |
| 2 | VCO 2 wave | Pitch target | Assignment |
| 3 | Oscillator sync | ENV 1 key follow | Key mode |
| 4 | VCO 2 low | ENV 2 key follow | Arpeggio direction |
| 5 | PWM source | VCA LFO modulation | Arpeggio clock |
| 6 | Filter slope | Portamento mode | Clock division |
| 7 | Filter envelope source | Upper hold | Modulation pad hold |
| 8 | ENV 1 polarity | Lower hold | TUNE |

Selectors cycle through their published choices. The first step pair moves
VCO 1 by octaves, the second moves VCO 2 by semitones. Both stop at the
endpoints. TUNE is a momentary trigger. It interrupts playing during a
[manual scan](vco/computune.md). The tuning status meter is read-only.

## SMALL navigation

The [instrument interface](../package/metadata/small.json) opens at the VCF.
Use buttons 2 and 3 to change sections. Turn the encoder to select a control,
press to edit and use button 4 to return. MENU opens the program browser,
presets, page shortcuts including TUNE and Lower, and the full control list.
Lower controls remain available in Whole so a second sound can be prepared
before switching to Dual or Split. Upper and lower slot selectors use the
stored 0–63 indices. The Programs browser shows the original 11–88 addresses.

The first eight SMALL actions follow switch bank 1. The next four select
arpeggio, assignment, key mode and portamento. SMALL resolves these in
plugin order on a surface with no explicit override. The number of usable
actions and any reserved buttons depend on the controller. The waveform,
filter and contour drawings illustrate parameter settings. They do not
sample audio.

## Compatibility and verification

The parameter schema uses version 3. Enum codes, integer ranges and boolean
states retain their previous numerical values. State v18 and parameter
indices 0–128 remain unchanged. The command and meter do not enter patches.
Hosts must support parameter schema 3 to open the package.

Run `cargo test --locked --test control_layout --test small_surface` from
the repository root. The tests use RackForge's map resolver, action guide,
menu and rasterizer. Set `RF8_RENDER_SMALL=1` to retain RGB888 section frames
for 35 Lo Brass under Cargo's target directory. Tested viewports are
128 × 64, 240 × 128 and 480 × 272. Physical pickup, transport and lamp colors
still need a connected controller.
