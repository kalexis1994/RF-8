# RF-8 0.6.0 filter circuit

The [0.8.0 update](control_curves.md) replaces the HPF and resonance
control laws below and adds individual IR3109 pair calibration.

[Experiment](experiment_plan.md) · [Calibration and results](results.md) · [Rust entry point](../../src/filter.rs)

Use the [second edition module drawing, p. 12](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=12)
and the [later controller, p. 36](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=36).
Part designators below refer to voice A. Each of the eight voices has
independent capacitors. The filter experiments use a centered TP4
test signal. From 0.16.0 the [source mixer](../mixer/circuit_model.md)
feeds modeled module TP4 volts, including DC. The path ends at
the coupling network into the VCA. Gain normalization,
the VCA envelope, the decimator and the output safety curve are separate.

## Signal and feedback

```text
TP4 -> IC26A HPF -> R145A -> SUM -> stage 1 -> stage 2 -> stage 3 -> stage 4
             |                 ^                  |                     |
             |                 |                  +-> TR20A / C51A      +-> TR21A / C52A
             +-> C46A -> (+) IC25A                                      |
                         (-) <------------------- R135 / C44A <----------+
```

Both taps run continuously. The [Electric Druid redraw](https://electricdruid.net/roland-filter-designs-with-the-ir3109-or-as3109/)
also identifies the second and fourth buffers and the external resonance
path. Filtering precedes the existing FIR decimator so harmonics generated
by the nonlinear stages receive the same anti-alias filtering as the VCOs.

## Differential pairs and the HPF

IC25A and IC26A are BA662s. [Open Music Labs](https://www.openmusiclabs.com/wiki/BA662/)
documents part and clone measurements, including bias-dependent offsets.
Here every OTA uses an ideal matched bipolar pair at 25 °C. With
D = 2 kT/q ≈ 51.39 mV the normalized current is tanh(vdiff / D).
A [bounded rational approximation](../../src/filter/transconductance.rs)
replaces repeated exponentials in the audio loop. No BA662 bias offset,
buffer slew, chip noise or device-specific distortion was fitted.

IC26A integrates current on C45A (680 pF) and TR19A buffers the result.
R141A and R142A attenuate by 470 / 150470. Model the moving low component
L and the output H in volts with S = D × 150470 / 470.

```text
H = TP4 - L
dL/dt = 2π fHP × S × tanh(H / S)
```

The small-signal high-pass slope is 6 dB/octave. A zero setting opens the
path as specified in the [owner's manual, pp. 19–20](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=19).
The interpolated law 3000 × (200^slider − 1) / 199 retains RF-8's prior
upper estimate. The chip bias versus slider position remains unknown.

## Four integrating stages

IC27A is an IR3109. Use one shared transconductance and four integrating
capacitors in signal order C47A, C48A, C50A and C49A, each 240 pF.
The shunts R139A, R148A, R155A and R152A are 560 Ω. The local returns
R146A, R149A, R154A and R151A are 68 kΩ. R147A, R150A and R153A feed
the next stage through 68 kΩ. R145A is 150 kΩ. Alternate signs are
absorbed into the state convention, leaving both even taps positive.

```text
A = 68 / 150
B1 = 1 + A + 68000 / 560
B2 = B3 = B4 = 2 + 68000 / 560
Si = D × Bi
gm = 2π f × 240 pF × B2
dyi/dt = gm / (Ci × Bi) × Si × tanh((ui - yi) / Si)
```

For stages 2–4 the input is the preceding stage's voltage. Each local
differential voltage is the error divided by Bi. At 442 Hz the implied
gm is about 82.3 µS. The first pole is B2/B1 times faster than the
others. In [the discrete implementation](../../src/filter/calibration.rs)
the shared nominal capacitance cancels, leaving the measured capacitance
ratios and the first-stage rate correction. The [AS3109 datasheet](https://www.alfatriode.lv/eng/sc/AS3109.pdf#page=2)
describes a replacement. Its buffer current limits, input characteristics
and control sensitivity have not been imported as original Roland data.
This reduction assumes negligible additional input loading.

## IC25A resonance and level compensation

C44A (0.47 µF) carries the fourth tap through 100 kΩ and 1.5 kΩ to
the inverting input. The other input gets HPF output through C46A
(0.1 µF), R137A (150 kΩ) and a loaded divider. R138A (10 kΩ) is in
parallel with the 101.5 kΩ input path. Both OTA inputs have the same
final 1.5 / 101.5 attenuation. With HP denoting a unity-passband RC
high-pass function, the first stage sees

```text
load = 10 kΩ || 101.5 kΩ
feed = load / (150 kΩ + load) × HP(H, 0.1 µF, 150 kΩ + load)
return = HP(y4, 0.47 µF, 101.5 kΩ)
Sr = D × 101.5 / 1.5
u1 = A × H + k × Sr × tanh((feed - return) / Sr)
```

The feed term partly compensates bass loss as resonance increases. The
feedback always reads y4. TR20A and TR21A select which path reaches the
VCA. Each path includes its own approximation to a 1 µF bipolar capacitor
working into 100 kΩ + 470 Ω. We keep both paths charged, neglecting FET
leakage, switching noise and off-state loading. The output is divided by
5 × A to restore RF-8's nominal full-scale convention. This gain is
independent of resonance. The [VCA model](../vca/circuit_model.md) restores volts at its input and calibrates gain at TP6.

## Numerical implementation

The VCOs deliver four interval means per host frame. Above a nominal cutoff
of 0.16 times the host rate, split each interval in two and average the
results. The same physical states continue across that boundary. For a
local step h the shared pole coefficient is tan(π × min(f h, 0.18)).
The cap keeps ultrasonic modulation bounded. It also limits the realizable
frequency at very low host rates.

[The solver](../../src/filter/cascade.rs) starts with the implicit
small-signal solution. Linearize all four OTA currents and the return
current at that estimate, reduce each stage to an affine function, solve
the scalar loop again, and commit capacitor states once. Repeat the
nonlinear correction once more if the first-stage change exceeds 10 mV.
The feedback coupling capacitor participates in the same solve. There is
no extra sample delay in the loop. HPF current has its own single correction.

The oversampling transition, finite FIR stopband, high-frequency warping,
fixed-temperature device law and bounded iteration count remain numerical
approximations. For the next measurements see [the results](results.md).
