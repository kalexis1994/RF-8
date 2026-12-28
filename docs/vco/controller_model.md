# Late JP-8 controller and oscillator calibration

[Voice board](circuit_model.md) · [Experiment 002](refinement_plan.md) · [Results](refinement_results.md)

Use the late [module controller, p. 36](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=36)
and [pitch addendum, p. 39](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=39).
The earlier drawing on p. 11 uses a different noise circuit. The following
equations assume nominal parts, a warmed board and ideal switches.

## Per-oscillator tuning

The service example uses a core 20 cents sharp at 3 V and 30 cents flat
at 8 V. For each core, fit a line in octave space from the two signed
errors. Use the inverse before the KCV converter and the forward transfer
after quantization. The core sees additional analog modulation through the
same slope. This preserves small differences in the modulation response
even after correcting the keyboard scale.

```text
slope = 1 + (error8 − error3) / 6000
offset = error3 / 1200 + 3 × (1 − slope)
control = (ideal − offset) / slope
effective = slope × (quantize14(control) + modulation) + offset
```

The [Rust calibration interface](../../src/oscillator/calibration.rs) takes
two measured errors per oscillator. Check the raw 3 V and 8 V readings
against the modeled 0–10 V span, require positive slope and require the
corrected keyboard endpoints to fit the DAC. The inverse uses full precision.
The service example rounds the slope before its final subtraction.
The PROM's exact rounding, measurement counter, two startup passes, drift
and high-frequency curvature are unverified.

```rust
use rf8::{OscillatorCalibration, Rf8Processor};

let mut instrument = Rf8Processor::default();
let mut board = [[OscillatorCalibration::default(); 2]; 8];
// Service example for voice A, oscillator 1. Replace with signed bench data.
board[0][0] = OscillatorCalibration::from_errors_cents(20., -30.).unwrap();
instrument.set_oscillator_calibration(board);
```

Profiles follow physical slots A–H through voice reuse, program changes,
host resets and all-sound-off. The native Rust API supplies this board state
separately from a sound. The shipped Wasm uses sixteen nominal cores. No
calibration data is guessed or stored in presets.

## VCO-2 LOW

Follow the VCO2 RANGE SW line to TR1. With TR1 off, the +13 V rail drives
the virtual ground of IC1 pin 2 through R12 and R11, both 100 kΩ. R8 is
47 kΩ. With TR1 on assume a perfect ground at its collector. The difference
at LM-16 is −13 × 47 / 200 = −3.055 V. On the [voice board, p. 12](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=12),
R97A and R47A are both 100 kΩ. The offset thus has the same weight as KCV.

The [VSX-8 firmware study](https://github.com/wiz4rd-de/VSX-8/blob/8d365f9867161323965a9a45bceffa053c33a126/docs/fw-review-2026-12-06.md)
reports a substitution of key zero plus range. This is secondary evidence.
At 8′ that gives internal key 12 and ideal KCV of 2 V. With an A440
reference at 4.75 V, the result before quantization is
440 × 2^(2 − 4.75 − 3.055) = 7.869979 Hz. This also explains why simply
removing keyboard tracking does not specify an absolute frequency.

The panel default rounds the derived value to 7.87 Hz. Within half a panel
step the circuit sets the shift. Other settings specify a trimmed 8′
frequency at A440 with centered fine on a nominal core. Normal pitch bend,
modulation and fine tuning remain connected. Real TR1 saturation voltage,
component tolerance, keyboard substitution and offsets need verification.
For example, 100 mV at the conducting collector would reduce the magnitude
of the shift by 47 mV, raising the estimate by about 3.3%.

## Controller noise and vibrato

The [noise model](../../src/controller_noise.rs) reduces the two feedback
paths around IC4 to first-order responses.

| Range | Feedback resistance | Capacitance | Nominal corner |
| --- | ---: | ---: | ---: |
| Normal | R31 in parallel with R32, 94.74 kΩ | C76, 68 pF | 24.71 kHz |
| LOW | R32, 1.8 MΩ | C2, 1 nF | 88.42 Hz |

Each controller uses a deterministic random excitation shared by its four
voices. Two running filter states approximate range switching. The discrete
innovation scales with the square root of the integrated RC noise power.
AC coupling uses C86/R44 and C1/R2. Normal level interprets the dense
5 V peak-to-peak region in [section 24, p. 29](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=29)
as six standard deviations. That conversion is an assumption. Switch
transients, actual noise density, the TR8 source, gain regulation, diode
clipping and loading need physical data. The switched low-pass does not
establish an exact pink spectrum.

Section 22 calls for two octaves peak to peak. The existing vibrato control
keeps semitones as its unit and now reaches 12 in either direction. CC1
continues to add up to one semitone as a host performance control.
