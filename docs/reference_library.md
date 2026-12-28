# Jupiter-8 reference library

This index covers the original JP-8. Page references below use PDF page
numbers, starting at 1. The printed page in the owner's manual is generally
one less. Service references use the 50-page Synfo scan. Some mirrors split
the large drawings across pages.

## Primary evidence

| Document | Read first | Use |
| --- | --- | --- |
| [Roland JP-8 Owner's Manual](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf) | pp. 3–9, 10–15, 16–22, 23–25, 26–31 | Panel, connectors, player behavior, signal routing, memory, patch worksheets and specifications |
| [Roland JP-8 Service Notes, second edition](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf) | pp. 32–33 first, then 6–16, 24–30, 34–39, 40–46 and 48–50 | Revision selection, schematics, adjustment targets, PROM differences, DCB and early PCB layouts |
| [Roland Service Information 100204](https://synthfool.com/docs/Roland/Roland_Service_bulletins/Roland_JP-8_100204_08011983.gif) | August 1, 1983 | BA662A selection and parts list corrections |
| [Roland Service Information 100207](https://synthfool.com/docs/Roland/Roland_Service_bulletins/Roland_JP-8_100207_10061983_p1.gif) | October 6, 1983, [component](https://synthfool.com/docs/Roland/Roland_Service_bulletins/Roland_JP-8_100207_10061983_p2.gif) and [foil](https://synthfool.com/docs/Roland/Roland_Service_bulletins/Roland_JP-8_100207_10061983_p3.gif) sides | Module board ground loop change from serial 333050 and [output evidence](output/hardware_evidence.md) |
| [Roland technical specifications](https://support.roland.com/hc/en-us/articles/201945109-JUPITER-8-Technical-Specifications) | VCO Modulator through External Control | Cross-check panel ranges and routing against the scans |
| [Service notes mirror](https://synthfool.com/docs/Roland/Roland_Jupiter8/roland_jp8_service_manual.pdf#page=42) and [searchable index](https://analogpolyphonic.com/roland-jupiter-8/service-notes) | Interface board OPH122A and change table | Locate alternate scans when labels are unclear. Confirm each value against the drawing. |

The service volume combines the earlier drawings with later changes.
Page 39 refers back to a **separate** circuit description. The full standalone
description was not verified in this search. An index hit for “Circuit
Description” can be just the later tuning addendum. Keep that distinction
when citing it. The current library does not establish a complete set of
regional bulletins, a transistor-level die model or an authenticated firmware dump.

## Secondary evidence

See the [oscillator hardware evidence](vco/hardware_evidence.md) for a
14-bit JP-8 repair comparison, the probe locations and an independent
1S2473 sensitivity check.

| Reference | What it contributes | Boundary |
| --- | --- | --- |
| [Electric Druid, IR3109 filter designs](https://electricdruid.net/roland-filter-designs-with-the-ir3109-or-as3109/) | Jupiter 8 section and redraw of the second and fourth stage outputs | The AS3109 buffer figures describe a replacement device. Avoid treating them as original Roland limits. |
| [AMSynths, IR3R01 design and replica](https://amsynths.co.uk/2019/05/09/roland-ir3r01-clone/) | Pin functions, timing capacitor, slider loading and clocked key follow | A reconstruction with explicit open questions about the modulation input |
| [Voice board repair diary](https://jup8restoration.wordpress.com/2018/02/23/roland-jupiter-8-voice-board-repair/) and [internal photographs](https://jup8restoration.wordpress.com/2017/10/06/inside-my-jupiter-8/) | Physical board organization and how test mode isolates a voice | Observations from one instrument |
| [Kenton interface overview](https://kentonuk.com/ordering-info/what-kenton-products-do-i-need-to-work-with-my-synth/roland-jupiter-8/) and [Encore MIDI kit manual](https://www.encoreelectronics.com/jp8mk.pdf) | Distinguish original sockets, DCB interfaces and aftermarket MIDI | Retrofit behavior depends on the installed kit |
| [SynthMania factory patch sheets](https://www.synthmania.com/Roland%20Jupiter-8/Images/Roland%20Jupiter-8%20Factory%20patch%20sheets.pdf) | Named settings for controlled comparisons, including 31 and 35 | A visual reference. Verify slider positions, revision and patch provenance before using them as a test oracle. |

## Reproducibility

Both complete manuals were examined locally. Their SHA-256 identifiers are
listed to preserve pagination. Source PDFs stay outside version control.

| File | Pages | SHA-256 |
| --- | --- | --- |
| Owner's Manual | 32 | `90c3be2a5243ba2df84cee7717f407bf67ce0947bb8fcb88727601d96a0c4ed8` |
| Service Notes | 50 | `ed2e7c5a9090c72248f5c302464e0c211812342fbab2cac4c9af7c36f95bc1dd` |

Use the [circuit analysis](circuit_analysis.md) to interpret these sources and
the [validation plan](validation_plan.md) to translate them into tests.
