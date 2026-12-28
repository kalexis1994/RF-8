# RF-8 0.3.0 oscillator measurements

[Plan and tolerances](experiment_plan.md) · [Model and assumptions](circuit_model.md)

All values below come from the reduced Rust model and host tests. No JP-8
recordings or electrical traces were available. The pitch, width and depth
checks exercise calibration points used to build the model. They test
implementation consistency. They cannot independently confirm the hardware.

## Reproduce

Use the [build environment](../../README.md#build-and-verify) with RackForge
at 269d7b42. Start each scene with reset state except where noted.

```powershell
cargo test --locked --release -- --nocapture --test-threads=1
./tools/build.ps1
rackforge-core smoke package --preset ember
rackforge-core stress package --preset ember --voices 8 --frames 128 --blocks 1000
rackforge-core stress package --preset alloy --voices 8 --frames 128 --blocks 1000
```

## Numerical results

[Calibration tests](../../src/oscillator/measurements.rs) at A = 442 Hz,
with each rate run separately. Ratio uses the settled pitch node after 4 ms.
The range test counts master turns over 100 ms after 10 ms of settling.

| Rate | Worst pitch error, cents | C2 space, µs | High to null ratio | 2′ reference, Hz | 16′ with sync and X-MOD, Hz |
| --- | ---: | ---: | ---: | ---: | ---: |
| 44100 | 0.292969 | 29.994924 | 7.99999997 | 441.925209 | 441.962603 |
| 48000 | 0.292969 | 29.994924 | 7.99999997 | 441.925209 | 441.962603 |
| 96000 | 0.292969 | 29.994924 | 7.99999997 | 441.925209 | 441.962603 |

- The three service keys and two reserved keys passed the fractional
  reset check. Different DAC rounding at the two range settings accounts
  for the remaining difference after the three-octave shift.
- Section 10 uses MIDI 45 and a 2 Hz synchronized pulse. The reference
  uses zero cross depth to isolate the null. The second scene uses half
  depth. This substitutes a known electrical null for the initial workshop
  adjustment. The old model's 1.49 maximum at half travel fails this check.
- The pulse integral starts 0.413 cycle into the ramp. Its target is at
  the selector, before the output stage and any TP4 inversion. The 0.2.0
  minimum manual width of 6% would give about 228 µs at this pitch.

[Independent numerical checks](../../src/oscillator/numerical_reference.rs)
use normalized intervals for the first two rows. These are independent of
host rate. The decimator test is an additional diagnostic at 48 kHz.

| Check | Observed | Limit |
| --- | ---: | ---: |
| Four reset patterns × ramp, triangle and narrow pulse against 65536 midpoint samples per interval | 0.137437 mV worst error | 5 mV |
| Diode junction current balance at 4096 off-grid phases | 0.131620 nA worst residual | 5 nA |
| 10 kHz decimator amplitude | 1.000208 | 1 ± 0.001 |
| 36 kHz decimator leakage | −88.55 dB | below −60 dB |

The last row measures one out-of-band tone through the decimator alone.
It places no bound on total oscillator aliasing under modulation.

## Host and state

19 native tests passed in debug and release. State v2 uses 172 bytes.
All eight v1 program fixtures restore their first 36 parameters and fill
the six additional controls with defaults. The panel check exercised 42
controls, eight program buttons and bidirectional host messages.

The local Wasm run reported 0.247 realtime ratio for Ember Brass and
0.273 for Alloy Sync. Both passed the throughput target of 1. Smoke peaks
were 0.114382 for Ember Brass and 0.121360 for the unpacked Alloy Sync.
The preserved host test passed with both directories. These are single
runs, with no guarantee about worst-case callback latency or other hosts.

## RACE review

| Gate | Scope and next evidence |
| --- | --- |
| C1 topology | The nominal voice path is documented. Check TP4 polarity and loads against the selected board revision. |
| C2 controls | Service endpoints, idle and gate behavior covered. Obtain adjacent codes, tapers and LOW offset. |
| C3 nominal | Selected trim tests pass. Verify actual diode currents, fold symmetry, level trims and reset timing. |
| C4 variation | Open. Measure the 16 cores before choosing tolerance distributions. |
| C5 numerics | Local interval and junction checks pass. Compare the complete coupled sync and X-MOD loop with an independent transient simulation. |
| C6 physical | Open. Capture saw, pulse, fold, sine and TP4 on a documented warm instrument. |
| C7 runtime | The two throughput scenes pass. Repeat with worst-case modulation and a physical error budget. |
