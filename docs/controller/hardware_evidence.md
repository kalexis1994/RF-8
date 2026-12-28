# Controller evidence and calibration in RF-8 0.21.0

[Scan model](circuit_model.md) · [Bench plan](results.md) · [Cassette and sheets](../factory_programs.md)

The [0.22.0 model](modulation_depth.md) supersedes the vibrato dead zone below with a continuous bias curve. The cassette observations still apply.

## Digital control data

The [Encore retrofit manual, pp. 22–23](https://www.encoreelectronics.com/jp8mk.pdf#page=22)
describes 28 bytes per program. Bytes 02–18 hexadecimal match the order
of the 23 populated holds in the [Roland drawing](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=36).
Byte 01 describes VCO-2 range. It does not establish a capacitor at the
unused first channel of IC29. The manual says the machine does not check
the input range. Its recommended limits are useful evidence for trim.

| Control | Encore range | Observed in the [archived transfer](https://sunshine-jones.com/roland-factory-data-cassettes/) | Scanned RF-8 |
| --- | --- | --- | --- |
| VCO LFO depth | 13–255 | 17 zeros and four other values below 13 | Zero at rest, active travel above 13 |
| VCO ENV depth | 14–255 | 32 zeros and one other value below 14 | Zero at rest, active travel above 14 |
| VCO-2 fine | 5–250 | 98–250 | Code 128 at center, 123 steps down and 122 up |

All codes in the table are decimal. The low-depth dead zones and exact
fine-tune center are hypotheses. RF-8 maps all inactive depths to code
zero when writing a command. During capture the voltage is continuous
and travels through the inactive region. A patch byte alone cannot
establish the analog gain or prove which voltages mute the circuit.
Tests sweep all 256 inputs on every route. The Direct mode bypasses this mapping.

## Physical units and faults

A [JP-8 owner’s repair report, post 32](https://gearspace.com/threads/roland-jupiter-8-searching-for-the-14-bit-interface-board.1164197/page-2)
describes a sawtooth superimposed on one oscillator's steady pitch CV.
Replacing the capacitors did not fix that fault. Replacing a TL082 did.
This provides a waveform shape and channel locality, without calibrated
amplitude or timing. The [Mezzoauto repair account](https://mezzoauto.blogspot.com/2017/05/roland-jupiter-eight.html)
also helps distinguish an individual pitch route from a parameter fault
shared across four voices.

The native calibration accepts signed effective leakage per capacitor.
Supply 16 currents in A1, A2 through H2 order for pitch, or 23 in the
populated address order for each module. A profile used on a different
bank size falls back to its common current. Positive values drain charge.
The calibrated instrument retains its profile across program changes.
Factory leakage stays at zero pending measurements.

```rust
use rf8::{Rf8Processor, ScanCalibration};

let mut instrument = Rf8Processor::default();
let mut currents_pa = [0.; 16];
currents_pa[8] = 1000.; // Synthetic E1 diagnostic
let pitch = ScanCalibration::pitch().with_hold_leakage_pa(&currents_pa).unwrap();
instrument.set_scan_calibration([ScanCalibration::module(); 2], pitch);
```

At startup the holds have staggered ages, with H2 just refreshed.
For the synthetic E1 test, 1 nA over 1.216 ms on 33 nF removes
36.85 µV, about 0.044 cents at 1 V/octave. The regression checks the
drop, recovery on the ninth slot and isolation of the other 15 holds.
Pitch uses elapsed time and freezes the loss during acquisition.
The module path uses the mean off-interval voltage.

No calibrated timing traces for TP1, TP2, inhibit and KCV, normal
per-channel droop slopes or full DAC linearity sweeps were identified.
The slot and aperture times remain estimates. The next useful capture
would pair switch timing with the selected capacitor voltage. Fit
current from the slope between refreshes and measure the switching
step separately before changing nominal profiles.
