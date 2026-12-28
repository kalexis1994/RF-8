# RF-8 0.20.0 converter and hold checks

[Model and references](circuit_model.md) · [Electrical checks](../../src/module_controller/tests.rs) · [Processor tests](../../src/module_controller/processor_tests.rs) · [HPF tests](../../src/filter/control_tests.rs)

## Numerical experiments

Run from the repository root with the sibling RackForge SDK available.

```sh
cargo test --locked module_controller -- --nocapture
cargo test --locked scanned_hpf -- --nocapture
cargo test --locked
```

| Experiment | Simulation result |
| --- | --- |
| All 256 codes through each of 23 panel mappings | All codes recovered |
| IC29 channel 7, zero to full command, first acquisition | C40 reaches 4.812555 V of 4.980469 V |
| Nominal 12-bit KCV step | 2.441406 mV or 2.929688 cents |
| Nominal 14-bit KCV step | 0.610352 mV or 0.732422 cents |
| Maximum post-trim error over 97 keys, 12-bit | 1.440430 cents |
| Maximum post-trim error over 97 keys, 14-bit | 0.360107 cents |
| Maximum closed-form difference from numerical integration | 1.427 × 10⁻¹⁰ V |
| Scanned HPF at 10 ms and steady state | 1769.952 Hz and 2603.577 Hz |

For the pitch comparison, use the same [service example](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=39)
for both resolutions. The core starts 20 cents sharp at 3 V and
30 cents flat at 8 V. These errors isolate quantization after a two-point
fit. They exclude settling, thermal drift and manufacturing spread.
The HPF step starts **at the buffer input** to isolate loading from scan
phase. Its endpoint depends on the assumed transistor and OTA laws.

The acquisition reference advances two coupled first-order equations by
65,536 midpoint steps per aperture. Tests vary the previous DAC value,
track time, settling pole and capacitor size, including coincident poles,
140 pA leakage and −1.2 pC injection. These are synthetic test conditions.
Address tests step two oscillator banks and all 23 panel cells, then
check separate controller clocks and LOW operation.

## Plugin checks

Formatting, Clippy with warnings denied and all 178 Rust tests passed.
Eight voices with staggered note-ons and edits to all panel routes
rendered identically in one 4096-frame block and blocks of up to 71
frames at 8, 44.1, 48, 96 and 384 kHz. The panel exchanged all three
Control DAC values with a simulated host and exposed 69 controls.

For release verification, compare 0.19.0 and 0.20.0 Wasm with the eight
factory programs at 44.1, 48 and 96 kHz on each of the four jacks.
Start transport and play MIDI keys 72 through 79 at velocity 96. Render
20 blocks of 128 frames. All 96 migrated v14 cases preserved the first
68 parameters and matched the old audio sample for sample in Direct.
The scanned checks alternated 14-bit and 12-bit by jack. Each changed
the audio and reproduced its own render exactly after v15 recall.
RackForge loaded the packaged instrument and passed the DIN clock test.

For the stress run, change the preset between ember and alloy and the
parameter value between 0, 1 and 2.

```sh
rackforge-core stress package --preset alloy --parameter 68=1 --voices 8 --frames 128 --blocks 1000
```

Elapsed time divided by 2.667 s of audio at 48 kHz, paired installed
runs in forward and reverse mode order.

| Version and setting | Alloy | Ember |
| --- | --- | --- |
| 0.19.0 | 0.855 / 0.623 | 0.612 / 0.691 |
| 0.20.0 Direct | 0.900 / 0.638 | 0.601 / 0.595 |
| 0.20.0 14-bit | 1.034 / 0.684 | 0.670 / 0.775 |
| 0.20.0 12-bit | 0.849 / 0.569 | 0.661 / 0.795 |

Initial installed runs ranged from 1.155 to 1.253 across the three modes.
The paired scanned runs took 1.73–2.05 process CPU seconds including
startup. Scheduling conditions varied. Ratios over one missed real time.
Worst-case block deadlines and repeatable CPU headroom remain open.

## Fitting a physical instrument

Record the serial number, controller and interface revisions, PROM,
service modifications and warm-up time. Capture both controller clocks,
TP2, 4051 address and inhibit edges together. Check the 32-slot
hypothesis, group order, aperture, code polarity and clock drift.
Correlate C40 with the buffered cutoff command and C45 with LM-31.
Probe loading matters especially on the unbuffered capacitors.

Capture zero and one-hot code voltages, then test adjacent codes across
major carries to quantify departures from additive bit weights. Measure
each KCV at its hold and buffered output, along with the note gate and
DAC test pin. Identify the panel conversion intervals that share the
interface DAC. Separate channel ordering from the charge trajectory.

With fixed commands, estimate leakage from the off-interval slope and
release charge from the instantaneous step. Vary the preceding address
and observe residual carryover. Fit the acquisition time constant from
voltage error versus track time before adding a nonzero leakage term.
Check pitch against octave spans and the external jack separately.

The native API keeps calibration outside patch memory. Example with
illustrative timings and ideal binary readings, ordered LSB first.

```rust
use rf8::{Rf8Processor, ScanCalibration};

let mut synth = Rf8Processor::default();
let weights: [f64; 8] = std::array::from_fn(|i| 5.0 * (1 << i) as f64 / 256.0);
let upper = ScanCalibration::from_measurements(160., 40., 180., 1., 0., 0.)
    .unwrap()
    .with_converter_readings(0., &weights)
    .unwrap();
synth.set_scan_calibration([upper, ScanCalibration::module()], ScanCalibration::pitch());
```

The arguments are slot µs, track µs, switch Ω, settling µs, leakage pA
and release pC. The pitch profile accepts 12 or 14 weights. A profile
with a different bit count leaves the selected DAC ideal.
