# JP-8 envelope signal path

[Timing and bench checks](results.md) · [Voice implementation](../../src/envelope.rs)

RF-8 models the external IR3R01 circuit from the second edition of the
JP-8 service notes. The internal transfer functions below are hypotheses.
No die schematic or calibrated TP7 and TP8 capture from an original
instrument was available for this fit.

## Panel and controller

[Panel D, p. 21](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=21)
shows two sets of 10 kΩ B sliders, VR8–11 and VR12–15. R1–6 load the
supply side of the attack, decay and release tracks with 4.7 kΩ each.
Sustain has a linear track. For position x measured from ground, the
[unloaded ADC approximation](../../src/envelope/timing.rs) is

```text
upper = (1 − x) × 0.47 / (1 − x + 0.47)
tap   = x / (x + upper)
T     = 1 ms × (Tmax / 1 ms)^tap
```

The last equation assumes a logarithmic time law versus tap voltage.
Only the endpoints come from [Roland's technical specifications](https://support.roland.com/hc/en-us/articles/201945109-JUPITER-8-Technical-Specifications).
Slider orientation, ADC loading, firmware conversion, scan timing and
the chip's internal conversion can all change intermediate times.

On the [late controller, p. 36](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=36)
the multiplexer holds the control levels. The model takes A, D and R
as held between edits in Direct. The [scanned controller](../controller/circuit_model.md)
samples the loaded tap through its 8-bit path in both hardware modes. For sustain, IC23 and IC25 use equal 47 kΩ
feedback and ground resistors, giving a nominal gain of two. R151/C26
and R162/C64 give 1 kΩ × 10 µF = 10 ms. Each four-voice board has a
[controller](../../src/envelope/controller.rs) with two such poles.
Start at the recalled voltage and keep integrating during silence. Ignore
offsets, multiplexer feedthrough, droop and component mismatch here.

## Voice modules

The [module schematic, p. 12](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=12)
and [service adjustment 20](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=28)
identify the two independent circuits on each voice. Suffix A identifies
the illustrated voice.

| Function | ENV-1 | ENV-2 |
| --- | --- | --- |
| Generator | IC39A | IC36A |
| Timing capacitor, pin 10 | C59A, 68 nF | C56A, 68 nF |
| Trigger coupling | C58A, 3.3 nF | C55A, 3.3 nF |
| Common time trim | VR22 | VR23 |
| Key follow | IC38A and TR28A | IC35A and TR27A |
| Service observation | TP8 | TP7 |

Pins 2–5 receive A, D, R and S through 22 kΩ, 19 kΩ, 19 kΩ and
4.7 kΩ respectively. REF is 10 V. The COM networks set a common
time scale. The resistors alone cannot determine the core current.
[AMSynths' IR3R01 study](https://amsynths.co.uk/2019/05/09/roland-ir3r01-clone/)
also leaves the MOD transfer open. RF-8 represents pin 10 charge by
its equivalent positive output voltage V. The conversion from the actual
capacitor voltage to the output remains unknown.

Gate at pin 13 is a level. C58A and C55A couple a gate edge to pin 14.
The drawn 3.3 nF and 22 kΩ suggest a 72.6 µs RC scale before chip loading.
The trigger threshold and minimum spacing are unknown. RF-8 preserves
charge on each attack and assumes no fixed dead time. In [Solo legato](../keyboard_modes.md#assign-mode)
a pitch change under a sustained gate updates the key-follow rate and
leaves both contour phases intact. Poly-2 rearticulates a reused slot
from its current charge.

```text
speed       = (68 nF / C) × key_rate / common_time_multiplier
attack rate = ln(rail / (rail − 10 V)) × speed / Ta
tail rate   = ln(100) × speed / Td or Tr
V(t + dt)   = target + (V(t) − target) × exp(−rate × dt)
```

Use an estimated +15 V charging asymptote. At 10 V solve the exact time
of crossing and use the rest of the sample to approach the current sustain
voltage. A falling gate changes the target to zero from any phase.
Decay and release times mean 1% of the initial error remaining. Sustain
can move in either direction during a held note. An idle voice continues
discharging both capacitors until each falls below 0.1 nV. The amplifier
can become inaudible well before this happens.

The [owner's manual, envelope section](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=22)
describes polarity and independent tracking. Apply ENV-1 sign after the
capacitor, before the pitch, PWM and selected cutoff routes. The PWM
path retains its own inversion. Existing signed modulation amounts still
multiply the selected signal. ENV-2 stays positive at the VCA and when
routed to the VCF.

## Key follow

Controller IC50 clocks TR31. R199 and C70 give an estimated 27.06 µs
charging constant. Use the drawing's 35 µs period and 7.5 V peak to
normalize the rising ramp. IC40 switches it separately for each envelope.
On each voice the comparator gets this ramp on its negative input and a
27 kΩ / 56 kΩ weighted sum on its positive input. A high comparator
output pulls MOD low. With tracking off the drawing labels MOD at ground.

```text
KCV       = (clamp(MIDI key, 36, 96) − 60) / 12 V
threshold = (56 × KCV + 27 × 15 V) / 83
ramp(t)   = 7.5 V × (1 − exp(−t / 27.06 µs)) / (1 − exp(−35 / 27.06))
key_rate  = time with ramp below threshold / 35 µs
```

The [calculation](../../src/envelope/calibration.rs) assumes a middle C
zero after IC30 range cancellation, a 1 V/octave slope and complete
inhibition during the positive MOD interval. It uses the cycle average
to avoid introducing a sampled ultrasonic carrier. Tracking off gives
unity speed. Tracking on slows lower keys more than upper keys and leaves
sustain voltage unchanged. Absolute speed relative to tracking off needs
bench verification. Comparator slew, hysteresis, transistor storage,
clock phase, pitch tuning error and temperature are outside this fit.
