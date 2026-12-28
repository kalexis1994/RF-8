# RF-8 0.5.0 • temperature, pitch dispersion and flyback

[Experiment plan](thermal_plan.md) · [Nominal core](circuit_model.md) · [Computune](controller_model.md)

The three new VCO controls are opt-in. The numbers below are **model
predictions**. We have no identified JP-8 with sixteen logged pitch traces,
die temperatures and simultaneous capacitor returns. The original sine
transfer table, diode fit and feedback constants are unchanged.

## Temperature and the exponential converter

The [module board drawing, page 12](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=12)
shows the following components for voice A.

| Function | VCO-1 | VCO-2 | Nominal value |
| --- | --- | --- | --- |
| Input series resistor | R7A | R59A | 10 kΩ |
| Ground shunt | R14 | R66A | 3.3 kΩ |
| Sensor series resistor | R13 | R65A | 390 Ω |
| PTC | R15 | R67 | TSP102 |
| Reference collector | R9A | R61A | 470 kΩ to +13 V |
| Array | IC2 | IC10 | 3046 |

[TI's 1985 applications book, PTC thermistor indicator](https://bitsavers.computerhistory.org/components/ti/_dataBooks/1985_TI_Linear_and_Interface_Circuits_Applications_Volume_1.pdf#page=42)
gives about 1 kΩ at 25 °C and a positive 0.7%/°C coefficient. Use this as
a local approximation. With a high impedance load and [thermal voltage
proportional to absolute temperature](https://www.davidhaillant.com/about-tempcos-in-exponential-converters/),
the implementation uses the following equations. D and S are the die and
sensor rises above 25 °C in kelvin.

```text
R(S) = 390 + 1000 × (1 + 0.007 S)
Z(S) = 3300 × R(S) / (3300 + R(S))
G(S) = Z(S) / (10000 + Z(S))
scale = G(S) / G(0) × 298.15 / (298.15 + D)
pivot = (13 / 470000) / (1000 pF × 10 V)
f = pivot × (nominal_hz / pivot)^scale × 2^(residual_cents / 1200)
```

The divider contributes 3227.75 ppm/K at 25 °C against 3354.02 ppm/K
for exact compensation. The 2765.96 Hz pivot assumes a virtual ground,
equal collector currents at zero differential base voltage, identical
devices and a stable reference current. Base loading, transistor mismatch,
temperature-dependent offsets and linearity feedback can move that pivot.
Small errors in the PTC curve matter because the two slopes nearly cancel.

[Repair notes on sensor mounting](https://jup8restoration.wordpress.com/2017/10/13/new-z80-cpu-arrives-for-my-jupiter-8-time-to-try/)
and the [voice board repair diary](https://jup8restoration.wordpress.com/2018/02/23/roland-jupiter-8-voice-board-repair/)
support modeling the sensor contact separately. Each of AB, CD, EF and GH
shares one die for VCO-1 and another for VCO-2. Each oscillator has its
own contact. [ThermalBank](../../src/oscillator/thermal.rs) integrates a
cascade of two first-order responses exactly for a held temperature target.
The die time constants of 280–320 s and contact constants of 4 or 6 s are
illustrative. The [service procedure, page 25](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=25)
specifies at least 30 minutes of warm-up. That provides a useful comparison
time but cannot determine either constant.

**Warm-up** sets the final rise from 0 to 15 °C. Processing silence advances
the thermal state. Transport resets, note stealing and patch changes keep
the temperatures. Zero bypasses drift immediately while the model cools.
A fresh instance starts at 25 °C. [Computune](computune.md) runs twice at
startup. Press TUNE to measure the current warm board again. Setting the
rise to zero also clears the thermal correction.
For +10 °C with zero spread, these are VCO-1 A offsets from its initial
frequency, before flyback correction.

| Elapsed | Die rise | Sensor rise | 440 Hz | 7040 Hz |
| --- | ---: | ---: | ---: | ---: |
| 30 s | 0.9516 K | 0.8294 K | +1.6453 ct | −0.8361 ct |
| 5 min | 6.3212 K | 6.2715 K | +3.6951 ct | −1.8778 ct |
| 30 min | 9.9752 K | 9.9749 K | +5.6390 ct | −2.8656 ct |

## Sixteen physical identities

**Spread** sets a 0–10 cent peak residual after two-point calibration.
The fixed steps below are an intentionally centered test population.
Multiply each by spread / 15. A repeated note follows the voice allocator.
There is no random pitch draw on attack.

| Voice | A | B | C | D | E | F | G | H |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| VCO-1 | −9 | 5 | −1 | 15 | 1 | −15 | 13 | −11 |
| VCO-2 | 3 | 11 | −13 | −7 | 9 | −5 | −3 | 7 |

For native tests, [OscillatorCalibration](../../src/oscillator/calibration.rs)
accepts a per-core residual and full-swing return time. Use only the residual
left after accounting for the quantized 3 V / 8 V fit, temperature and
modeled frequency curvature. The [service example on page 39](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=39)
illustrates the tuning algorithm. It supplies no population statistics.

```rust
use rf8::{OscillatorCalibration, Rf8Processor};

let mut instrument = Rf8Processor::default();
let mut board = [[OscillatorCalibration::default(); 2]; 8];
// Synthetic example for voice C, VCO-2. Units are cents and microseconds.
board[2][1] = board[2][1].with_post_tune_response(-0.6, 0.82).unwrap();
instrument.set_oscillator_calibration(board);
```

Native calibration survives reset and lives outside patch state. Spread
adds to the fitted residual. A positive panel flyback overrides all bench
times. Leave both controls at zero when testing individual readings.
Patch state v3 stores 45 controls in 184 bytes. Versions 1 and 2 restore
their original 36 and 42 controls with neutral extension values.

## Returning the integration capacitor

TR2A and TR8A shunt C6A and C23A directly. R17A and R69A (270 Ω) are
outside those branches. Their product with 1000 pF cannot establish the
reset duration. **Flyback** sets a 0–2 µs full-swing return. The test
case of 0.77 µs comes from 10 V divided by the [TL080 typical unity-gain
slew rate of 13 V/µs, page 4](https://media.digikey.com/pdf/Data%20Sheets/Texas%20Instruments%20PDFs/TL080_Rev_Sep_2015.pdf#page=4).
TI uses 18 pF compensation, 2 kΩ and 100 pF loading. The drawing shows
10 pF at C7A and C24A. The actual FET, comparator delay and recovery
are unknown. The estimate gives a useful sensitivity test only.

[Flyback](../../src/oscillator/flyback.rs) approximates the return by a
constant negative slope. To approximate VR3/VR6 linearity correction,
retain the first two terms of the ideal charging rate expansion. With
target frequency f and return duration t, the rise takes 1 / (f × (1 + f t))
seconds and the period adds t. For t = 0.77 µs the resulting pitch errors
are as follows.

| Target | Uncorrected | With first-order trim |
| --- | ---: | ---: |
| 442 Hz | −0.58911 ct | −0.00020 ct |
| 3536 Hz | −4.70726 ct | −0.01280 ct |
| 14000 Hz | −18.56283 ct | −0.19903 ct |

[Integrator](../../src/oscillator/integrator.rs) keeps charge and direction
across substeps. Each tap uses its existing integral in reverse during
discharge. Hard sync begins at the master threshold and discharges the
slave from its present voltage. A half-charged slave takes half the time.
After eight complete master periods within one substep the algorithm
reuses the last interval for additional ultrasonic edges. The sine feedback
filter retains its existing interval-average approximation for multiple
edges. No FET charge injection or explicit gate delay is included.

## Verification and next measurements

- Run `cargo test --locked thermal:: -- --nocapture` and
  `cargo test --locked flyback_tests -- --nocapture`. At 44.1, 48, 96 and
  192 kHz, test the thermal response against a single exact time step
  and the simulated periods against the above equation. A separate
  131072-point time-domain quadrature checks saw, triangle and pulse
  with natural and forced returns. Worst tested mean error was 32.36 µV.
  These checks quantify numerical agreement inside the model.
- The two Wasm builds gave byte-identical mono output for all eight
  neutral factory programs over 4096 frames at 44.1, 48 and 96 kHz
  with eight note-ons and clock events. Each new control independently
  changed Alloy Sync. RackForge passed smoke, MIDI clock and eight-voice
  stress tests. The panel exchanged all three parameters with a mock host.
- To replace the example values, log voice ID, board revision, ambient and
  contact temperature, tune events and the same low, middle and high notes
  on each core from cold start through 30 minutes. Repeat after tuning.
  Record DC-coupled IC3A/IC11A outputs with comparator and gate timing.
  Keep raw return shapes, voltage scales and sample interval. Separate
  propagation delay from the 90–10% fall, then check partial sync returns.
  Under a linear fall the full duration is the 90–10% time divided by 0.8.
