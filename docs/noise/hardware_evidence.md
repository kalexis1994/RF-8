# RF-8 0.15.0 noise evidence and calibration

[Signal path](circuit_model.md) · [Simulation results](results.md) · [Calibration API](../../src/controller_noise/calibration.rs)

## What the public evidence supports

The search covered original JP-8 controller repairs, TP4 calibration,
noise spectra, VCO-2 comparisons, TR8 selection and gain control in
English, Japanese and German. No calibrated TR8 or TP4 spectrum, IC3/C90
step response or matched pair of noise controller traces with a known
Jupiter-8 board revision was located. A patch recorded through the audio
output also contains the mixer, filters and amplifier.

| Source | Evidence and use |
| --- | --- |
| [Roland service adjustment 24, p. 29](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=29) | NORMAL target near 5 Vpp in the dense region at TP4. The printed LOW example supports a clipping check. There is no stated observation duration, bandwidth or probability for the dense region. |
| [Roland revision notes, p. 37](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=37) and [replacement procedure, p. 38](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=38) | A replacement can leave an old and new board together. Roland instructs the technician to match the surviving board's VR1 to the new board. This supports mixed configurations and relative calibration. The separate R21 level modification is outside the noise path. |
| [Gordon Reid's original instruments and filter measurements](https://www.soundonsound.com/reviews/arturia-jupiter-8v) | Reid used averaged white-noise spectra to compare filters, including his JP-8 and the instrument used by Arturia. The reported cutoffs belong to the filter path. They cannot establish TR8 bandwidth. |
| [Open Music Labs measurements of two BA662As](https://www.openmusiclabs.com/wiki/BA662/) | Input offset magnitudes of 30 and 250 µV and buffer offsets of −5 and +25 mV give useful component test cases. The selected chip came from a TB-303. Neither is identified as JP-8 IC3. Buffer offset depends on bias. |

## Why the LOW level changed

The [revised schematic, sheet 36](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=36)
shows two loops around IC3. C90 sets the operating current via TR33.
R34 feeds the buffer back to the inverting input shunted by C6.
Version 0.14.0 included the first loop and absorbed the second in the
gain estimate. The [revised stage](../../src/controller_noise/regulator.rs)
tracks both capacitor voltages. At the 192 kHz circuit clock, use the
previous capacitor voltages for the current tick and advance each by
net current times elapsed time divided by capacitance.

```text
differential = TR8 after C5 + input offset − V(C6)
buffer = 470 kΩ × bias current × tanh(differential / (2 VT)) + buffer offset
dV(C6)/dt = (buffer − V(C6)) / (100 kΩ × 10 µF)
dV(C90)/dt = (I(diode and R214) − (V(C90) + 15 V) / 1 MΩ) / C90
```

For fixed small-signal gain A and time constant τ = R34 C6, the linear
transfer to the buffer is A(1 + sτ)/(1 + A + sτ). The zero is at 0.159 Hz.
The pole is at (1 + A)/(2πτ). It moves as the detector changes the bias.
At the provisional operating point this pole lies near 69.4 Hz, close
to the separate IC4 LOW pole of 88.42 Hz. C6 substantially reduces the
energy reaching LOW and TR7. Its influence on broadband NORMAL RMS is
small. DC gain approaches unity, so static input offsets survive at the
buffer while C86 blocks them from the audio path.

The [early board, sheet 11](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=11)
provides a provisional common source reference. With VR1 at 23.5 kΩ,
the two modeled TL082 stages imply about 1.535 mV RMS before C5 over
the 96 kHz simulation band. This corresponds to a flat one-sided
amplitude density near 4.954 µV/√Hz. Matching the late reference of
0.66754 V RMS at IC3 requires A ≈ 435, or about 47.55 µA with an ideal
470 kΩ load and a bipolar pair at 25 °C. The midpoint trim, matched
TR8 density, ideal load and six-sigma conversion are assumptions.
Input impedance, finite OTA output resistance and source selection
could change these values. The [sensitivity experiment](results.md#sensitivity-and-board-matching)
shows why TP4 level alone cannot determine the gain.

## Applying future measurements

Use one `NoiseCalibration` per controller in A–D and E–H order.
All calibration methods return `None` outside their supported range.
Keep fitting and measurements outside the real-time callback.

1. Use `with_source_spectrum` with two (Hz, nV/√Hz) pairs taken at TR8
   before C5. Convert one-sided power density to amplitude density first.
   The fit solves for a plateau and one low-pass pole. For a discrete pole
   with update fraction b, the squared inverse gain is
   1 + 4(1 − b) sin²(πf/fs)/b². Equal readings give a flat source.
   A rising spectrum or a drop steeper than one pole requires a different
   model. `with_source_ratio` replaces the relative plateau level and
   preserves the shape. Avoid inferring source density from filtered audio.
2. Use `with_early_trim_ohms` for a known VR1 setting. For a mixed pair,
   `match_early_level` estimates VR1 from simultaneous unclipped NORMAL
   TP4 RMS readings with the current early trim and a common bandwidth.
   It solves for the early two-stage broadband gain by bisection. Verify
   the result at TP4. A colored input, AC coupling and bandwidth limits
   affect the estimate. Out-of-travel solutions are rejected.
3. Use `with_late_preamp_gain` for the IC3 small-signal gain above the
   feedback corner at the reference C90 voltage. `with_ba662_offsets`
   takes signed effective input µV and buffer mV. The component tests
   use positive input signs as examples. Both offsets default to zero.
4. Use `with_gain_control` for the magnitude of the local fractional
   gain slope per volt and C90 in µF. Independently determine the slope
   from bias or small-signal gain versus detector voltage. Check both
   attack and recovery against simultaneous IC3/C90 data. The default
   slope remains provisional. The service sheet gives no TR33 curve.
5. Install both profiles with `Rf8Processor::set_noise_calibration`.
   These native settings persist across resets and patch recall. The
   two board selectors are stored in the patch. No random component
   mismatch is assigned to factory programs.
