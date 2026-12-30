# D3 JP PWM Brass

RF-8 maps [Modern Jupiter A3](modern_jupiter.md#reading-a3) to D3. The
[isolated C minor chord](https://youtu.be/2ACvI70f2Wk?t=67) in the Roland
Cloud walkthrough provides a timing and timbre reference. The screen
shows C, E-flat and G held for about 1.43 s. Peaks around 262, 311 and
392 Hz support MIDI 60, 63 and 67 with both oscillators at 8 feet.

## Patch choices

The panel estimate reproduced the peak brightness but closed the filter
too early. ENV-1 still drives pulse width and the 18 dB/octave filter
tap together. That tap is an option for the software bank. The original
hardware modes remain 12 and 24 dB/octave.

- Move ENV-1 attack from 43% to 41% and decay from 46% to 75%. Keep
  sustain at zero. Set PWM depth to 88% and filter depth to 91%.
- Use 36% cutoff and 5% resonance. Set the saw 14 cents above the pulse
  and Source Mix to 55%. The observed spacing near 392 and 395 Hz
  suggests a slight detune, with uncertainty from the software effects.
- Set ENV-2 attack, decay and sustain to 21%, 48% and 94% to keep the
  chord audible as the harmonics recede. Set VCA level to 65%.
- Use 95% Stereo width with Stereo echo off. Original bypasses the monitor.

These settings fit the existing RF-8 controls. They apply only to D3.
The clip ends before key-up so both release settings remain unchanged.
The recording cannot determine the original hardware response or the
precise phaser and room settings of the software demonstration.

## Listening comparison

At 48 kHz, trim 1.4 seconds from the onset around 1:06.94. Play the same
reference A, one second of digital silence and one RF-8 render B per WAV.
Use simultaneous gates at velocity 96 after 512 silent frames, omitting
the preroll from B. Velocity and exact gate times are estimates. Apply
3 ms and 20 ms edge fades. Use one gain per render to match full-clip
RMS with the [D1 measurement filter](jupiter_glide.md). Keep that 20 Hz
high-pass out of the listening path. Local reference audio stays outside Git.

The table gives the 1.8–8 kHz share of total power in dB within each Hann
window after measurement filtering. Sum the two channel spectra before
computing the ratio. Times are milliseconds from the clip start.

| Source | 0–60 | 60–140 | 140–240 | 240–360 | 360–520 | 520–740 | 900–1350 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Video | −31.0 | −13.1 | −10.3 | −12.0 | −19.2 | −29.7 | −46.8 |
| 0.40 stereo | −46.5 | −20.9 | −10.6 | −33.3 | −48.8 | −53.3 | −55.6 |
| 0.41 stereo | −34.2 | −15.7 | −10.0 | −12.6 | −18.9 | −30.6 | −47.2 |
| 0.41 dry | −33.8 | −15.3 | −10.1 | −12.3 | −19.1 | −30.7 | −47.0 |

At 30–140 ms the video measures 4.1 dB above the 900–1350 ms sustain.
The stereo render moved from 12.4 to 4.3 dB. The first 140 ms still
have a smaller upper-band share than the reference. The sustained
side/mid ratio is −2.7 dB against −4.5 dB in the video. The 240–360 ms
share ranges from −12.6 to −12.0 dB with gates at 512, 11008, 24832
and 42496 frames after reset. This checks phase sensitivity on one chord.

Run `cargo test --locked --test jp_pwm_brass` for a dry mono regression
without reference audio, fades or level matching.
