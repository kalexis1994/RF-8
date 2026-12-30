# RF-8 sound sets

RF-8 0.41.0 offers 32 playable sounds to the [64 Jupiter-8 patch sheets](factory_programs.md).
The references describe a timbre to aim for. Several productions used other synthesizers,
layering and studio effects. These RF-8 interpretations have not been matched against
isolated studio tracks. The plugin contains parameter settings only. It ships no recordings,
melodies, programmed sequences or third-party bank files.

## Choosing sounds

Search by title or bank in PLAY. SMALL shows the code at the start of the name.
The segmented PLAY display uses lowercase **b** and **d** for banks B and D. The ivory number
keys still recall factory addresses 11–88. A–H still recall the first eight user slots.

A full program sets both buffers to the same sound and starts in Whole mode.
To make a layer, recall a base program, switch to Dual, then choose the second
sound from **Lower patch**. Try B1 over C5 with the balance toward Upper.
For Split, try C3 over A4. Part selectors change only the 39 voice controls,
so assignment, glide and the rest of the performance setup come from the base program.
Save edits with **WRITE** in User memory.

## A · Radio Icons

[Reverb Machine's Legends index](https://reverbmachine.com/sounds/legends-arturia-famous-synth-presets/)
helped identify familiar keyboard parts. The sounds below were programmed directly in RF-8.

| Slot | Reference | What to try |
| --- | --- | --- |
| A1 | Van Halen · Jump | Play short midrange chords. Two slightly detuned saws drive a 12 dB/octave brass attack. |
| A2 | a-ha · Take On Me | Play above middle C. The envelope narrows the pulse as the upper saw fades. |
| A3 | Eurythmics · Sweet Dreams | Hold close voicings to hear slow pulse movement against a detuned saw. |
| A4 | Michael Jackson · Thriller | Use short low notes. A small amount of noise sharpens the front of the solo bass. |
| A5 | Europe · The Final Countdown | Sustain a high note for delayed vibrato over octave saws. |
| A6 | Queen · Radio Ga Ga | Try repeated bass notes. Two pulses share a moving width. |
| A7 | The Cars · Let's Go | Modulate VCO-2 pitch against VCO-1 hard sync. Reduce ENV depth for a narrower sweep. |
| A8 | New Order · Blue Monday | Play detached notes low on the keyboard. Poly-2 keeps releases short. |

[MusicRadar's Thriller discussion](https://www.musicradar.com/news/thriller-synth-sounds)
informed the bass reference. [SynthMania](https://www.synthmania.com/jupiter-8.htm)
associates the original 15 Cars Sync with Let's Go. Compare A7 with 15 for a different
oscillator mix and sweep.

## B · Screen Icons

| Slot | Reference | What to try |
| --- | --- | --- |
| B1 | [Blade Runner](https://www.musicradar.com/news/blade-runner-best-synth-sound) | Hold the brass until the filter opens. Use the bender for a slow pitch approach. |
| B2 | [Beverly Hills Cop · Axel F](https://www.musicradar.com/tuition/tech/get-the-sound-of-harold-faltermeyers-axel-f-541573) | Play single notes with a slight overlap for a short glide. |
| B3 | [Stranger Things · Eight Fifteen](https://reverbmachine.com/blog/stranger-things-synths-eight-fifteen/) | Leave space for the long pluck tail. A quiet lower saw adds body. |
| B4 | Twin Peaks | Hold a low chord. A triangle rounds off the moving pulse. |
| B5 | The Terminator | Strike a single key. Cross-modulation and a fast pitch fall produce a metallic impact. |
| B6 | Chariots of Fire | Let the noise layer rise with the saw. Lower Source Mix for less air. |
| B7 | Escape from New York | Play a low solo line with glide. Increase cutoff to bring the pulse forward. |
| B8 | Tron Legacy | Try detached low notes to hear the filter transient. The arpeggiator starts off. |

## C · Patch Workshop

| Slot | Design | Starting point |
| --- | --- | --- |
| C1 | Resonant Octaves | [The G's resonant bass](https://musicbytheg.com/2017/09/25/tutorial-resonant-bass-with-diva-and-pg8x/) adapted to RF-8. Tune the upper saw ten cents sharp and vary resonance around halfway. |
| C2 | Double Saw Foundation | Two low saws at nearly the same pitch. Hold one note to hear their beat. |
| C3 | Mellow Octave Keys | A quieter high saw over a low-sustain envelope. Raise ENV-2 decay for a longer ring. |
| C4 | Glass Decay | A low initial cutoff and deep filter envelope give a brief bright edge. |
| C5 | Slow Saw Bloom | Two detuned saws open gradually. Adjust ENV-1 attack separately from ENV-2. |
| C6 | Pitch Scoop Brass | Inverted ENV-1 nudges VCO-1 upward to pitch while ENV-2 drives filter and amplitude. |
| C7 | Moving Silk | Two pulse oscillators an octave apart share a slow LFO. Compare manual width with PWM. |
| C8 | Sample and Hold Radio | A stepped random LFO drives the resonant filter. Raise Source Mix to favor noise. |

B3 and C2–C4 adapt ideas from [Reverb Machine's Eight Fifteen walkthrough](https://reverbmachine.com/blog/stranger-things-synths-eight-fifteen/).
C5 and C6 follow the oscillator and envelope routing in [Roland's poly preset guide](https://articles.roland.com/sound-design-jupiter-8-model-expansion-poly-presets/).
C7 and C8 are RF-8 experiments.

## D · Modern Jupiter

The [first eight Roland Cloud recreations](modern_jupiter.md) occupy D1–D8.
Choose **D3 JP PWM Brass** in PLAY or SMALL. **D4 JP Arpeggio** starts the
local arpeggiator on key press when loaded as a full program.

## Community banks and format

[Bjoern Bojahr's TAL-J-8 bank](https://www.kvraudio.com/product/50-free-sounds-for-tal-j-8-by-bjoern-bojahr)
offers 50 patches and Lower variations. [DigiD Collection 02](https://synthtools.co.uk/sound-library/downloads/roland-jp-08-digid-presets-collection-2/)
targets the JP-08 PRM format. Both are useful listening and programming leads.
Neither format loads directly in RF-8. Redistribution rights for the original files
were not established.

The sources are [radio.json](../programs/radio.json), [screen.json](../programs/screen.json),
[workshop.json](../programs/workshop.json) and [modern.json](../programs/modern.json). Values use the host parameter units.
The build checks bank membership, IDs, order, parameter names, integer steps and bounds.
Indices 64–95 extend both part selectors. All previous indices are unchanged. State v19 adds optional Mix width.
The eight Modern Jupiter programs use it by default. States through v18 load dry.
State v20 adds optional Stereo echo for D1. All earlier states load with echo off.

After building the Wasm package, run `node tools/render_sound_sets.mjs` from the repository root.
Open `local/verification/panel/RF-8-0.41.0-sounds.html` in a browser. Every button plays one
MIDI 60 note at velocity 96 in mono at 32 kHz. The note releases after 1.248 seconds.
The last 50 ms fade to silence at two seconds. The renderer preserves relative levels.
Use the plugin to judge full release times, stereo routing and polyphony.
