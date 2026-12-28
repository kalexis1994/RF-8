# RF-8 0.9.0 amplifier circuit

The [0.10.0 revision](hardware_evidence.md) supersedes the fixed bias,
level time constant, LFO clamp and shared controller described here.

[Calibration results](results.md) · [Voice amplifier](../../src/amplifier.rs) · [Filter boundary](../vcf/circuit_model.md)

The [owner's manual, page 20](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=21)
assigns the amplitude contour to ENV-2. Its level control sets the
programmable loudness of a patch. The LFO switch has four positions.
The master volume is downstream. RF-8 implements this separation with
the existing envelope generator and LFO, one shared control signal and
eight independent amplifiers. The reference is the revised module
controller, with a fixed R212 in place of VR5.

```text
level -> TR17 -> IC12 bias                   TP7 -> VR18 -> TR25A
LFO -> IC13 -> TR18/19/20 -> IC12 -> LM-39 -> IC34A -> TR30A
                                                |
VCF 2 or 4 -> C51A or C52A -> R160A or R161A -> IC28A -> IC29 -> R166A -> TP6
                                                |                          |
                                         VR17A balance                jack board IC1
```

## Shared control

Trace the [later controller, page 36](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=36)
and [change list, page 37](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=37).
The [offline solver](../../build_support/amplifier_bias.rs) uses the
same [PNP equation](../../build_support/emitter.rs) as the filter.
Assume 25 °C, ideal common-base current transfer and 600 mV at 100 µA.
The BA662 cells use the [bipolar pair](../../src/bipolar.rs) with
D = 2kT/q ≈ 51.39 mV and differential current fraction tanh(v / D).

- Model a linear 0–5 V command, R91 = 22 kΩ, C14 = 0.47 µF, R92 =
  560 kΩ to +15 V and R212 = 10 kΩ. Reduce the source and pull-up to a
  Thévenin source and solve for TR17 bias. Subtract the residual at zero
  to match the specified mute endpoint. Interpolate 513 offline values.
  The loaded time constant uses C14 times the parallel combination of
  all three resistors, about 3.19 ms. Dynamic emitter resistance near
  the knee and DAC refresh steps are omitted.
- With no delay, assume ±5 V at the LFO input of R119. Use the
  inverting gain −120/390, feedback capacitance C97 read as 1.5 nF
  (180 µs) and a −0.6 V output clamp for D15. Roland lists C97 as a
  change to suppress edge clicks. The diode drop and source amplitude
  are estimates. The controller follows the host sample rate.
- R121–R123 each supply 47 kΩ. The three downstream paths use 180,
  470 and 470 kΩ. Model the four positions as all grounded, one
  470 kΩ branch open to the source, the 180 kΩ branch open to the
  source, then all three open to the source. Grounded branches still
  load the node. R110 is unclear on page 36. Use the 330 Ω value on
  the [earlier drawing, page 11](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=11).
  The bit order and depths require hardware confirmation.
- Assume 31 mV effective unpedalled reference at IC12. This is a
  working bias estimate consistent with a near-midpoint VR18 after
  adjusting TP6. R106 = 100 kΩ converts current into LM-39 voltage.
  The normalized LFO and level drive are shared across the two
  four-voice groups in single-timbre mode. Delay, pedal loading,
  external CV and differences between controllers remain unmodeled.

## Per-voice gain and balance

The [voice module, page 12](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=12)
shows a 0–10 V envelope at TP7. The envelope drives TR25A through
R189A = 56 kΩ and VR18A = 0–47 kΩ. For R equal to their sum, solve

```text
TP7 = I × R + 0.6 V + (D / 2) × ln(I / 100 µA)
IC28 bias = I × tanh((LM39 × 470 / 100470) / D)
```

Store I × R at R₀ = 79.5 kΩ in 10 mV increments. Translating the
lookup voltage by (D / 2) × ln(R / R₀) and dividing its result by R
implements the other trims without an iterative solve during rendering.
IC34A receives LM-39 through R188A and R187A. Approximate TR30A by
unity bias transfer. The early D13A substitution is outside this model.

The selected filter path already contains its 1 µF high-pass coupler.
Restore volts using 5 × 68/150 V per normalized unit. R160A or R161A
and R162A divide that signal by 100470/470. Apply the signed balance
term at the other input. For VR17A wiper fraction w, the voltage is
15 × (2w − 1) V into 4.7 MΩ plus the wiper source resistance
100 kΩ × w × (1 − w), loaded by R163A = 470 Ω. Add the selected
IC28 input offset to this voltage. The net sign below includes IC29's
inversion. Interpolate bias over four substeps before the existing FIR.

```text
IC29 input current equivalent = IC28 bias × tanh((divided audio − balance − offset) / D)
TP6 steady voltage = current × 100 kΩ × 68 / (68 + 2.2)
```

## Loaded output

IC29 uses R165A = 100 kΩ in parallel with C53A = 15 pF. R166A = 2.2 kΩ
drives one 68 kΩ input on the [jack board, page 19](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=19).
IC1 sums A–D and E–H separately with 47 kΩ and 22 pF feedback.
The [voice output](../../src/amplifier/output.rs) integrates the
1.5 µs and 1.034 µs poles together using the exact response to held
current. For a held first-stage target u and initial states x and y,
use a = exp(−dt / τ₁), b = exp(−dt / τ₂) and g = 47/68.

```text
x' = u + a × (x − u)
y' = b × y − g × ((1 − b) × u + τ₁ × (a − b) × (x − u) / (τ₁ − τ₂))
```

The identical linear pole contributions can be evaluated per voice.
From 0.18.0 the [jack board](../output/circuit_model.md) receives
signed bus volts before decimation. It applies IC1 limits separately
to A–D and E–H and routes the result to the volume and phones circuits.
From 0.19.0 the [IC29 overload solver](../output/hardware_evidence.md)
uses the equations above during linear intervals and integrates slew
and rail holds separately. Measured swing, recovery, transistor leakage,
temperature-dependent offsets and switch feedthrough remain open.
