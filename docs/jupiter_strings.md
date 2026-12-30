# D2 Jupiter Str

[Modern Jupiter](modern_jupiter.md) maps the Roland Cloud A2 preset to
RF-8 D2. The [panel at 0:48](https://youtu.be/2ACvI70f2Wk?t=48) gives
approximate control positions. The recording includes software effects.
The pitch, motion and gain adjustments below apply only to this program.
They cannot establish a common calibration for original JP-8 hardware.

## Register and movement

The [first isolated chord](https://youtu.be/2ACvI70f2Wk?t=30) begins
around 30.83 s. The keyboard and the spectrum support G minor with MIDI
55, 58 and 62, assuming the leftmost C is 36. The pairs around 196/198,
233/235 and 294/297 Hz favor two 8-foot oscillators. The original D2
interpretation put both one octave lower. Most of its sustained power
fell below 155 Hz, where the recording has little energy.

On a [separate held chord](https://youtu.be/2ACvI70f2Wk?t=37), peaks near
164.7/166.4, 196.0/198.1 and 293.4/297.2 Hz suggest offsets of roughly
18 to 22 cents. Sidebands about 5 Hz apart around the upper peaks and a
low-frequency component near 5 Hz support the PWM rate estimate.
These observations do not uniquely determine waveform, phase or effects.

Version 0.40 sets the pulse 19 cents above the saw, with 0.6 cents of
spread, 55% Source Mix, 43% pulse width and 75% PWM at 4.96 Hz. The
12 dB/octave filter uses 61% cutoff and 3% resonance. ENV-2 attack, decay
and sustain move to 67%, 68% and 78%. Release remains at 48% because the
comparison ends before note-off. VCA level is 51%. Width is 100% and
Stereo echo stays off. Select Original for the dry version.

## Listening and measurements

Use 48 kHz stereo, 512 silent frames after reset and a simultaneous
note-on at velocity 96. Omit the preroll. These are test assumptions.
The listening WAVs contain the same three-second reference, one second
of digital silence and three seconds of RF-8. Apply 3 ms and 20 ms edge
fades on each clip. Match B with one constant gain using full-clip RMS
after the same 20 Hz measurement filter as [D1](jupiter_glide.md).
Keep the filter out of the listening path. The local recordings and
renders stay outside Git.

For each stereo clip, measure the first two windows relative to the RMS
at 800–2800 ms. For the same sustain window, sum both Hann-windowed
channel power spectra and report band shares relative to total power.
Side/mid is the RMS ratio of the difference and sum signals.

| Clip | 0–150 ms | 150–350 ms | 65–155 Hz | 1.6–3.2 kHz | 3.2–6.5 kHz | Side/mid |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Video | −14.8 dB | −4.8 dB | −38.5 dB | −20.9 dB | −32.9 dB | −3.7 dB |
| RF-8 0.39 | −8.9 dB | +0.8 dB | −1.1 dB | −33.8 dB | −48.3 dB | −11.6 dB |
| RF-8 0.40 | −15.9 dB | −4.6 dB | −46.1 dB | −21.1 dB | −33.0 dB | −3.9 dB |
| RF-8 0.40 dry | −15.5 dB | −4.8 dB | −45.5 dB | −21.3 dB | −32.9 dB | Mono |

For the second check, compare two seconds near 37.04 s with 800–2800 ms
of a fresh MIDI 52, 55, 62 render. Use only the sustain because earlier
notes overlap the onset in the recording. The 1.6–3.2 and 3.2–6.5 kHz
bands are 1.1 and 0.8 dB higher in RF-8. Side/mid is −4.4 dB against
−4.7 dB. The software reverb, instantaneous beating and release remain
uncertain. Run `cargo test --locked --test jupiter_strings` for the dry
register, presence and onset checks without a recording.
