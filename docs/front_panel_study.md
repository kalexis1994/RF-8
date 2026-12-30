# RF-8 front panel study

Design references gathered on 0.22.1. The [0.32.0 PLAY surface](../package/web/play.html)
keeps program selection, part switching and memory available across eight tabs.
The [schema](../package/metadata/parameters.json)
supplies 128 saved parameters and two transient Computune bindings. The [catalog](../package/metadata/presets.json)
defines the factory and user banks. State v19 also stores Stereo width for Mix in Audio Output.

## Twelve photographs of original instruments

Use the overhead views for proportions and the oblique views for control
shapes. Lighting, paint wear and camera white balance vary across units.
Keep the photos external and draw the panel using RF-8 branding.

| Source | Photograph | What to inspect |
| --- | --- | --- |
| [Retro Gear Shop](https://retrogearshop.com/products/roland-jupiter-8-synthesizer) | [Overhead](https://retrogearshop.com/cdn/shop/products/1.-Roland-Jupiter-8-Top-100736_3594x1797.jpg?v=1654690499) | Relative widths, panel margins and alignment with the keyboard |
| [Soundgas](https://soundgas.com/products/roland-jupiter-8-encore-midi) | [SN 242801](https://soundgas.com/cdn/shop/files/Roland-Jupiter-8-Synthesizer-SN242801-2.jpg?v=1707852333) | Straight-on reference for the orange strips, rails and two control rows |
| [Matrixsynth](https://www.matrixsynth.com/2019/11/roland-jupiter-8-synthesizer-sn-161629.html) | [SN 161629](https://4.bp.blogspot.com/-6BonxJvACGo/XbxpbnzdRCI/AAAAAAAMu2A/VB3dwSRwu4sn_pmuQdW7xpBqARCQeTo6QCNcBGAsYHQ/s1600/s-l1600-2.jpg) | Lit red patch display and button spacing |
| [SynthMania](https://www.synthmania.com/jupiter-8.htm) | [Left detail](https://www.synthmania.com/Roland%20Jupiter-8/Images/Jupiter-8_left_closeup.JPG) | Knurled knobs with red marks, LFO ticks and paired fader caps |
| SynthMania | [Left panel](https://www.synthmania.com/Roland%20Jupiter-8/Images/Jupiter-8_left.JPG) | VCO modulator routing, arpeggio keys and LEDs |
| SynthMania | [Center](https://www.synthmania.com/Roland%20Jupiter-8/Images/Jupiter-8_center.JPG) | Range and waveform scales, source mix and patch digits |
| SynthMania | [Bender](https://www.synthmania.com/Roland%20Jupiter-8/Images/Jupiter-8_bender+mod.JPG) | Separate performance area, momentary modulation pad and lever |
| SynthMania | [Right panel](https://www.synthmania.com/Roland%20Jupiter-8/Images/Jupiter-8_right.JPG) | ENV switch order, VCA modulation and preset colors |
| [Soundgas](https://soundgas.com/products/roland-jupiter-8-131144) | [Right detail](https://soundgas.com/cdn/shop/files/Roland_Jupiter-8_4.jpg?v=1730804561) | Filter source, slope legend, VCA and both ADSRs |
| Syntaur | [Macro](https://cdn.syntaur.com/images/models/rolandjupiter8/U738e.jpg) | Metal switch stems, fader stripes, button steps and recessed lamps |
| [Matrixsynth](https://www.matrixsynth.com/2020/07/1982-roland-jupiter-8-vintage-analog.html) | [SN 151364](https://3.bp.blogspot.com/-OX_9ObPwRvM/XyMaDawuulI/AAAAAAANUFk/4EDhW--y6vYl2n_T9OzKTg_UOVRKsiAWwCNcBGAsYHQ/s1600/8.jpg) | Arrowheads, label spacing and the orange routing tags |
| [Matrixsynth](https://www.matrixsynth.com/2018/12/halion-sonic-se-roland-jupiter-8-w-mods.html) | [Oblique detail](https://4.bp.blogspot.com/-JclFKfDettw/XALjWI4Y74I/AAAAAAAMBRw/IEVQpyP2VecrA2Bvzp2Ueo-46MvUFJRvACLcBGAs/s1600/5.jpg) | Display bezel, side trim and button height |

## Layout

The upper row carries synthesis controls. The lower row carries performance
and memory keys. Keep a continuous charcoal faceplate, fine pale rules and
a thin dark line across the orange module headings. Draw a dark nameplate
inside each heading. Reserve orange tags below the controls for routing
sources. Use raised black caps with an ivory line, short metal toggles and
black rotary selectors with red indicators. Show exact values on focus and
during edits so the graduated scales stay readable.

Approximate upper-row shares from the Soundgas overhead photo, measured
between the side rails and rounded for layout, are 13% master, 6% LFO,
11% modulator, 9% VCO-1, 17% VCO-2, 7% mix and HPF, 13% VCF, 4% VCA
and 20% envelopes together. Enlarge narrow groups to fit usable targets.
At smaller widths, break between complete modules and keep the memory bar
reachable. The VCF and both envelopes should be simultaneously accessible.

On the original, the ivory 1–8 keys enter patch numbers. The separate
A–H keys select patch presets. For RF-8, let two successive digits select
a factory address such as 3 then 5 for **35 Lo Brass**. Show the first
digit as pending, allow Escape to cancel, and light the confirmed address
only after RackForge accepts it. Use the catalog ID, e.g. `jp-35`.
Keep the host selector for search, browsing and non-factory sounds. A host
selection clears any incomplete entry. A single active address fits Whole
mode. [Dual and Split](keyboard_modes.md) show both patch numbers. The A–H
keys recall saved combinations. Keep oscillator mix distinct
from the original Upper/Lower balance knob.

## Parameter map

Each ID has one owner. The first two groups of rows below cover synthesis
and performance. The last three collect infrequent RF-8 adjustments under
Advanced in PLAY. Keep patch-dependent settings available while editing.

| Area | Control treatment | Schema IDs |
| --- | --- | --- |
| Master | Volume and tune knobs | `output-level`, `master-tune-hz` |
| LFO | Two faders and a waveform selector | `lfo-rate-hz`, `lfo-delay-seconds`, `lfo-shape` |
| VCO Modulator | Depth faders, target and source switches, independent width and amount | `vibrato-depth`, `pitch-envelope-depth`, `pitch-modulation-target`, `pulse-width`, `pulse-width-modulation`, `pwm-source` |
| VCO-1 | Cross-mod fader and stepped selectors | `cross-modulation`, `oscillator-one-octave`, `oscillator-one-waveform` |
| VCO-2 | Sync and low switches, tuning knobs, waveform selector, low-range detail | `oscillator-sync`, `oscillator-two-low-range`, `oscillator-two-semitones`, `oscillator-two-cents`, `oscillator-two-waveform`, `low-base-hz` |
| Mix and HPF | Source mix knob and HPF fader | `oscillator-mix`, `highpass-cutoff` |
| VCF | Five faders, three-position slope switch and envelope toggle | `filter-cutoff`, `resonance`, `filter-slope`, `filter-envelope-depth`, `filter-envelope-source`, `filter-lfo-depth`, `keyboard-tracking` |
| VCA | Level fader and four-position switch | `vca-level`, `vca-lfo-modulation` |
| ENV-1 | ADSR, key follow and polarity | `envelope-one-attack`, `envelope-one-decay`, `envelope-one-sustain`, `envelope-one-release`, `envelope-one-key-follow`, `envelope-one-polarity` |
| ENV-2 | ADSR and key follow | `envelope-two-attack`, `envelope-two-decay`, `envelope-two-sustain`, `envelope-two-release`, `envelope-two-key-follow` |
| Arpeggio | Rate, clock, division, enable, orange range and yellow direction keys | `tempo-bpm`, `arp-clock`, `clock-division`, `arpeggiator-enabled`, `octave-span`, `playback-direction` |
| Bender | Spring lever, three toggles and two depth faders | `bender-position`, `bend-vco-one`, `bend-vco-two`, `bend-vcf`, `bend-vco-depth`, `bend-vcf-depth` |
| LFO modulation | Pad, hold, rise, two toggles and depth controls | `pad-press`, `pad-hold`, `pad-rise-seconds`, `pad-vco-enabled`, `pad-vcf-enabled`, `pad-vco-depth`, `pad-vcf-depth` |
| Advanced · Voice | Thermal, oscillator and filter variation | `thermal-rise-celsius`, `tuning-spread-cents`, `flyback-microseconds`, `vcf-spread` |
| Advanced · Hardware | Board and controller profiles | `noise-board`, `lower-noise-board`, `mixer-board`, `control-path`, `vcf-calibration`, `pad-pitch-profile` |
| Advanced · Output | Jack, attenuation, loads and noise | `output-jack`, `line-pad`, `phones-level`, `line-load-kohms`, `xlr-load-ohms`, `phones-load-ohms`, `output-noise` |

## Implementation references

Reviewed the local source trees. These are separate design precedents.

| Project | Where to look | What to carry over |
| --- | --- | --- |
| RF-106 · e7d7c3d | `plugin-ui/src/lib.rs` and `plugin/package/web/styles.css` | Rust/Wasm rendering, fader group scales, two-position switches, integrated lamps, persistent program selector and MIDI Link targets |
| RF-5 · a33fec4 | `docs/UI_ARCHITECTURE.md`, `plugin-ui/src/panel.rs`, `light.rs` and `texture.rs` | Typed panel map with full schema coverage, material layers, responsive sections and pointer capture |
| RF-D · 2c898f2 | `tools/rf_d_voice_panel.py`, `plugin/package/web/voice.css` and `panel.js` | Generated voice panel, SVG hardware, immediate local feedback, latest-value queue and recovery from rejected writes. The checked-in pilot HTML is a separate limited view. |

Use a separate Rust/Wasm UI crate. Split the RackForge bridge, program
state, panel map, input gestures and control rendering into small modules.
Keep the existing audio component independent. Follow the host's
`docs/WEB_PLUGIN_API.md` and use its injected `<rf-program-select>`.
Attach `data-rackforge-parameter-index` to each editable target. Validate
the parent, origin and protocol. Use bounded requests and one in-flight
write per parameter. Apply `parameter_changed` to the affected control
without rebuilding the panel or losing focus.

## Implemented synthesis controls

The [page map](../plugin-ui/src/pages.rs) groups the [hardware controls](../plugin-ui/src/layout.rs)
by function. Each of the first four pages keeps independent Upper and Lower controls
mounted. Hidden controls continue to receive RackForge parameter changes.
Only the selected page and part participate in hit testing. The next four pages
share the performance and hardware settings. More follows the active part for pulse bias.

Landscape layouts display one strip at a time. At 800 × 480, A–H and WRITE
sit next to the selector and the number lamps stay below the controls. At
768 × 1024 the instrument uses two rows per page. Narrower displays wrap
modules and allow the active page to scroll. The adjustment list in More
can also scroll independently of the memory keys.

The [panel light](../plugin-ui/src/lighting.rs) uses the RF-5 convention.
A distant source at (−1, −1, 1.2) relative to the panel center illuminates
the controls from the upper left. SVG paint gradients, metal highlights,
cast shadows and CSS relief share that direction. Toggle shafts reverse
independently of the light on their metal tips. Program lamps and the
seven-segment display emit their own light.

The SN 242801 photograph anchors the switch order, wave symbols, range
markings, printed signal paths and mixer position. VCO-1 uses four
footage stops. The larger VCO-2 range has 49 semitone settings. The
mixer has a center mark and two labeled input arrows. The original
two-part activity lamps are omitted because the host supplies no
per-part LFO phase. The RF-8 pitch envelope preserves its signed depth.

The [travel curves](../plugin-ui/src/travel.rs) invert the log frequency
and cubic vibrato mappings in the [program compiler](../build_support/factory.rs).
Manual PWM shares the compiler's [256-code curve](../build_support/modulation_depth.rs).
The source switch reveals one of two independent host parameters in a
single physical slot. Selecting LFO or ENV-1 leaves manual bias intact.
The full width remains editable in More using the same write queue.
Low-range base frequency stays with the hardware adjustments.
The [coverage tests](../plugin-ui/src/tests.rs) check the 39 synthesis controls and 31 shared controls
against the packaged schema and exercise transfer curves and switch order.

## Performance and memory

The Soundgas overhead and SynthMania close-ups above guide the master
knobs, orange range keys, yellow mode keys, five toggle stems, four depth
faders and the textured lever. The Bender page keeps these controls next to
the modulation pad. Master controls share the arpeggiator page.
DIN, CC119, local clock, division and pad hold
are RF-8 adaptations. A double-click centers master tuning. The red [TUNE key](vco/computune.md) follows the Master Tune knob as shown on the
[front panel, printed p. 2](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=3).
Tape transport remains outside this panel. The [Assign Mode drawing, printed p. 12](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=13)
places four white caps before Hold, with the numbers above and a shared
Poly bracket below. RF-8 uses the same legends and a red lamp on each
cap. The status line reports Solo's single voice or pair of voices.
The keyboard strip adds green Hold keys,
turquoise Key Mode and patch selectors. The blue part buttons remain
beside the tabs. The five-octave strip sets the Split boundary directly,
with semitone buttons on either side.

The lever and incoming MIDI bend sum before limiting. Full travel feeds
up to one octave of pitch modulation. Full filter bend is an estimated
±1 V at the cutoff summing node. The end stops and linear lever response
are design assumptions awaiting measurements. The momentary pad uses
the existing AL-6 model. Neither gesture is latched in stored state.

The original A–H keys recall combinations of patches. RF-8 assigns them
to the first eight user slots, each containing a complete setup. The red WRITE key calls the host
save dialog. The [program library](../src/program_memory.rs) validates
numbered IDs, payloads and storage paths before installing snapshots.
A fresh save uses the first free slot. Replacement keeps the slot and
captures the current panel. Selecting the same address restores its saved
values. Empty keys stay inactive. No preview or test patches ship.
