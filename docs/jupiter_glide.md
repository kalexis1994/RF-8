# D1 Jupiter Glide

The [A1 walkthrough at 0:18](https://youtu.be/2ACvI70f2Wk?t=18) shows the Roland Cloud
panel. The software instrument includes processing unavailable on the original
module board. No isolated hardware take or numeric patch dump is available.
RF-8 keeps the two-oscillator architecture, Whole mode and Poly-1.
Negative ENV-1 on VCO-2 produces the sweep. Portamento is off.

## Hardware model

The [two feedback capacitors](../src/oscillator/integrator.rs) on each module
hold independent charge. The previous initialization started all 16 at zero.
An irregular, fixed set of fractions now seeds them at engine reset. The fractions
are a simulation choice. Equally spaced copies can cancel a unison fundamental.
Key-down, release and reassignment leave the running cores alone. Oscillator
sync still follows the master reset. This affects phase across the whole bank.
See [thermal drift and reset](vco/thermal_and_reset.md) for the temperature,
trim and flyback model.

## Patch decisions

The screen suggests a fast VCA attack and almost no pitch release. In RF-8,
zero release brings ENV-1 to 1% in 1 ms. The pitch then jumps during a short
chord while the amplifier still passes the signal. D1 now matches ENV-1 decay
and release with zero sustain. This keeps the pitch trajectory continuous
through note-off. ENV-2 has a softer onset, higher sustain and longer tail.
The fine offset, PWM rate, depth, cutoff, mix, VCA and 2.1-cent residual spread
are voicing choices on the existing controls. The other 95 patches retain their voice settings.

## Regression measurements for 0.33 and 0.34

Run `cargo test --locked --lib chord_tests -- --nocapture`. At 48 kHz,
release MIDI 48, 55, 60 and 64 at 60 ms. The VCO-2 pitch control advances
15.28 semitones over the next 2 ms with the old timing. With the new timing
the change was 0.20 semitones in 0.34. Version 0.35 now advances 0.085
semitones in this interval, the same as continuing to hold the keys.
The zero-release control test changes 19.45 semitones at the new depth.
A second check repeats eight notes across 127- and 4096-frame host blocks.

Dry Mix measurements below use the built Wasm, 48 kHz, velocity 96 and
256-frame blocks. Start at frame 512 and release at frame 100608.
Measure RMS over 0–100 ms and 1.5–2 s from render start. The eight-note
check uses MIDI 40, 47, 52, 55, 60, 64, 67 and 72.

| Dry render | Four-note onset | Four-note sustain | Eight-note peak |
| --- | ---: | ---: | ---: |
| 0.33.0 | −11.4 dBFS | −23.7 dBFS | 0.769 |
| 0.34.0 | −12.7 dBFS | −18.5 dBFS | 0.725 |

Changing only the starting charges gave −11.3 and −23.6 dBFS in the four-note
test. Most of the change in attack relative to sustain comes from the patch.
These tests cannot diagnose device underruns or establish a match to the video.

## Isolated chord from the walkthrough

In the [frame at 0:09](https://youtu.be/2ACvI70f2Wk?t=9), the first and third
B-flat keys are depressed along with D and G in the fourth octave of the
keyboard. With the first C mapped to MIDI 36, this gives G minor over B-flat
(46, 70, 74, 79). The octave assignment, simultaneous onset, hold time and
velocity are test assumptions. The recording may include earlier note tails.

Using the same render settings and windows as above gives the following
RF-8 measurements. The stereo row uses the left channel for RMS and both
channels for peak.

| RF-8 render | Onset | Sustain | Peak |
| --- | ---: | ---: | ---: |
| 0.33.0 dry | −11.4 dBFS | −23.9 dBFS | 0.640 |
| 0.34.0 dry | −12.8 dBFS | −18.9 dBFS | 0.619 |
| 0.34.0 stereo | −12.6 dBFS | −18.9 dBFS | 0.673 |

The dry difference between onset and sustain drops from 12.5 to 6.1 dB.
The table above describes the local renders only.

### Listening comparison with the recorded chord

The [A1 sound test](https://youtu.be/2ACvI70f2Wk?t=9) from The Sound Test
Room supplies a 1.40 s stereo excerpt starting around 9.09 s. The recording
includes the tail of earlier notes, software effects and video compression.
The RF-8 clips start at note-on, omitting the first 512 frames of silence.
Both sources have peaks close to 58, 233, 294 and 392 Hz, consistent with
the 16-foot oscillator playing the four keys above. Timing is approximate.

Use a second-order 20 Hz Butterworth high-pass from zero state on both
channels before measuring. This reduces the influence of slow offsets.
Compare 0–100 ms with 600–1400 ms using mean power across both channels.
For the latter window, sum the two Hann-windowed FFT power spectra and
divide the power from 2 to 6 kHz by the total. Side/mid compares RMS of
L − R with L + R. Listening clips have 3 ms and 20 ms edge fades only.
The matched level uses filtered RMS over the entire 1.40 s window.

| Source | Attack minus sustain | 2–6 kHz share | Side/mid |
| --- | ---: | ---: | ---: |
| Roland Cloud A1 | −2.9 dB | −6.5 dB | −4.7 dB |
| RF-8 0.33 dry | +5.6 dB | −10.6 dB | Mono |
| RF-8 0.34 dry | +1.5 dB | −15.1 dB | Mono |
| RF-8 0.34 stereo | +1.3 dB | −15.0 dB | −8.4 dB |

The new envelope moves the onset closer to the demonstration. Sustained
upper harmonics move farther away. Width alone changes their share by
only 0.1 dB in 0.34. The recording and listening page stay outside Git.

## 0.35 coupling and voicing

The [Mix summer](output/circuit_model.md) has no series capacitor equivalent
to the balanced output network. The [module filters](vcf/circuit_model.md)
already have 1 µF tap capacitors ahead of IC28. Starting them empty passes
the positive selector bias through the opening VCA. The nominal time constant
of 100.47 ms explains why the effect overlaps short chords.

At the first audio frame after reset, each voice estimates the mean TP4 voltage
from the two [mixer paths](mixer/circuit_model.md). Pulse averages use the
initial duty before gate modulation. Ramp and triangle integrate the nonlinear
OTA current uniformly over 0–10 V. The centered sine and noise approximation
retains input offset. This initial estimate ignores sync, cross modulation,
shaper asymmetry and clipping within a cycle. Actual samples still use the
full signal path. An active HPF holds the input bias. With HPF bypassed the
four integrators and three output capacitors start at the DC solution, including
the return path and any BA662 trim offsets. Note events never recharge them.

With D1's 0.34 settings, this change alone takes the signed mean of the
first 100 ms from +0.192 to −0.017 of full scale, with the same sustained
2–6 kHz share to 0.1 dB. These are finite-window means, not steady DC values.
No extra high-pass or equalizer was added to Mix. The other 95 patches also
use charged initial conditions, with their original panel settings.

D1 retains the 16′ pulse, 4′ saw and 24 dB tap. The narrower pulse and light
PWM, oscillator mix, fully open VCF, 38% resonance, 2% HPF and VCA level
are listening adjustments. The longer ENV-1 decay and matching release
keep the rising partial in motion. A candidate ridge in the recording passes
roughly 750 Hz at 600 ms and 1204 Hz at 1200 ms. With G5 held, the RF-8
VCO-2 pitch command gives 771 and 1181 Hz there. The ridge identification
is tentative because several harmonics overlap. The ENV-2 attack and sustain
control the onset independently. Shared VCF and envelope laws are unchanged.

| Source | Attack minus sustain | 2–6 kHz share | Side/mid | Sustain centroid |
| --- | ---: | ---: | ---: | ---: |
| Roland Cloud A1 | −2.9 dB | −6.5 dB | −4.7 dB | 1717 Hz |
| RF-8 0.34 stereo | +1.3 dB | −15.0 dB | −8.4 dB | 499 Hz |
| RF-8 0.35 dry | −2.0 dB | −9.4 dB | Mono | 1472 Hz |
| RF-8 0.35 stereo | −2.8 dB | −9.2 dB | −4.7 dB | 1438 Hz |

Use the same windows and 48 kHz render as above. The centroid is weighted
by the summed channel power spectrum. The 2–6 kHz share remains 2.7 dB
below the reference in stereo. The single chord cannot establish a general
hardware calibration or identify the software effects.

## 0.36 onset and low register

The 0.35 and 0.36 listening WAVs use the same reference samples for A,
one second of silence and a 1.4 s RF-8 render for B. Match the filtered
full-clip RMS with a constant gain. Use a 3 ms fade-in and a 20 ms fade-out
on each clip. The recording already has signal in its first frame. Earlier
note tails make the true gate time uncertain. These are measurements
relative to clip start. Keep the engine silent before the first MIDI event.

| Stereo WAV | 5–15 ms vs sustain | 15–30 ms vs sustain | 0–100 ms vs sustain | 35–80 Hz share |
| --- | ---: | ---: | ---: | ---: |
| Video | −3.6 dB | −2.5 dB | −2.8 dB | −15.9 dB |
| RF-8 0.35 | −20.4 dB | −11.6 dB | −2.8 dB | −17.4 dB |
| RF-8 0.36 | −4.1 dB | −1.7 dB | −0.8 dB | −16.2 dB |

Use the same 20 Hz measurement filter and 600–1400 ms sustain window as
above. This table includes the edge fades. The 35–80 Hz band contains the
low B-flat fundamental. Reducing the HPF alone changed this share by less
than 0.2 dB. Raising VCO-1 pulse width from 10% to 12% kept the low register
closer across four gate positions (512, 11008, 24832 and 42496 samples
after reset at 48 kHz). The pulse still moves with the LFO.

ENV-2 attack moves from 34% to 14% (about 111 to 15 ms nominal). Sustain
rises from 73% to 98% and VCA level drops from 91% to 66% to keep the body
near the previous level. These changes favor the first 30 ms. The first
100 ms now average 2 dB higher relative to sustain than the reference.
The onset still has less energy at 2–6 kHz. ENV-1, the filter, stereo
width and all common signal processing retain their 0.35 settings.

## Optional Mix width

The original mono Mix signal stays in the center. The [monitor stage](../src/stereo_width.rs)
adds a filtered difference of two slowly modulated taps to one channel
and subtracts it from the other. The paths center on 13 and 22 ms.
The excursion rate is 0.37 Hz. Bass filtering and side-only peak control
keep the center intact. This is an RF-8 listening option, separate from
the Jupiter-8 circuits. There is no extra voice, feedback echo or reverb.

Select **More → Audio Output → Stereo width** or the SMALL output page.
Zero reads **Original** in PLAY. Full recalls D1–D8 start at 90%, 55%, 39%,
32%, 46%, 35%, 22% and 43%. Lower settings and separate jacks have no
independent widening. Mono renders bypass the stage. The two-channel
average matches the dry signal within floating-point precision.
