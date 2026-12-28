# Public Jupiter-8 projects

This is a map of independent references. The RF-8 implementation uses its own
Rust code and the [Roland drawings](../reference_library.md). No external
engine, ROM, audio, artwork or PCB layout was imported. Public visibility
alone does not grant redistribution rights. Check the relevant license and
each asset before reuse.

## Closest references for the oscillator work

| Project and inspected revision | Evidence worth using | Limits and RF-8 decision |
| --- | --- | --- |
| [VSX-8](https://github.com/wiz4rd-de/VSX-8/tree/8d365f9867161323965a9a45bceffa053c33a126) | This software model publishes its [service note review](https://github.com/wiz4rd-de/VSX-8/blob/8d365f9867161323965a9a45bceffa053c33a126/docs/sn-review-2026-12-05.md). The correction to the saw and pulse DC levels is particularly useful. | Checked the selector and R102A on the original module sheet and the trim procedure on p. 26. Use those voltages for X-MOD. MIT terms for the project's own code. |
| [Polykit VCO-1](https://github.com/polykit/vco-1/tree/794ec51134795b032cbedcef70194ff5f79896d9) and [VCO-8](https://github.com/polykit/vco-8) | Hardware inspired by the Roland oscillator. Useful for planning a bench test of the integrator, current sink and reset. | The discrete 2N3904/BC847BS implementation in VCO-1 differs from the array on the Roland board. Keep original device designations and values in RF-8. |
| [Saturn16](https://github.com/petergreis/Saturn16/tree/d715bff31e06d19348435fb5337f1df3e804bf0b682fe3cdc386181603386a96) | Sixteen-voice software instrument with a measurement workflow and a reported LOW setting of about 7.7 Hz at 8′. | Its README identifies Arturia Jup-8 V as the voicing reference. Treat that figure as a comparison point for another emulator. |
| [JUPITER-8](https://github.com/SeatrrrSaturn/JUPITER-8/tree/b09a40d61b3d584fa10eb7a2aea47cd5ed0b0bd6) | JUCE synthesizer using oversampling and PolyBLEP. A useful comparison for rendering discontinuities. | Oscillator anti-aliasing choices do not establish the original control voltage or reset transient. |

## Related work

- [Jupiter-8 expander](https://github.com/lucedoriente/Jupiter-8/tree/29a3f9e2c710b9fc543d6d14c5eea930f0df35b6)
  provides KiCad work for studying board organization. Review the project's
  CC BY-NC-SA and PolyForm noncommercial terms before considering any reuse.
- [Jupiter-8 Editor/Assigner](https://github.com/craigyjp/Jupiter-8-Editor-Assigner/tree/29e6ea92553cf18ddebc60d9adabc35d5379e3b8)
  concerns control and assignment with paired JP-08 units. Its scope is useful
  for future control work, with no direct physical VCO measurements.
- [AMSynths AM8120](https://amsynths.co.uk/home/products/oscillators/am8120-jp-8-vco/)
  is an additional hardware reference. Keep the option of a dedicated sine
  modulator separate from the Roland selected-wave connection.

## A disagreement to measure

The [VSX-8 specification](https://github.com/wiz4rd-de/VSX-8/blob/8d365f9867161323965a9a45bceffa053c33a126/SPEC.md)
marks its 2.04 Hz LOW base as a design choice. Its
[firmware review](https://github.com/wiz4rd-de/VSX-8/blob/8d365f9867161323965a9a45bceffa053c33a126/docs/fw-review-2026-12-06.md)
discusses the key substitution, range and fine control. RF-8 has no
independently verified firmware trace. The owner's manual establishes
keyboard independence. It does not resolve the competing frequency estimates.

RF-8 0.4.0 uses a [nominal 7.87 Hz estimate](controller_model.md#vco-2-low)
from the revised board and the reported key substitution. The 0.3.0
default was 2 Hz. Compare 2.04 Hz, 7.7 Hz and the estimate at 8′
with centered fine, no pitch modulation, no sync and a visible saw. Capture
at least ten cycles per range on a documented JP-8. Repeat while changing
notes. Record individual reset intervals and control voltages before
deciding on a fixed offset or a different transfer law.
