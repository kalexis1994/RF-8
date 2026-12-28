# Comparing 31 Lo Strings, 35 Lo Brass and 11 Neg Sync

## Reference status

The [Legowelt screening](legowelt_screening.md) adds independent
hardware examples and comparisons with similar sounds in each register.

[SynthMania](https://www.synthmania.com/jupiter-8.htm) lists all three
programs from the original machine and identifies added reverb. Its
performance examples are listening references. No external performance
audio was analyzed. [Jupiterbyjay](https://jupiterbyjay.gumroad.com/l/factory1981)
advertises an all-key 24-bit, 44.1 kHz library for all 64 programs. This
is a commercial source. Its captures have not been acquired or verified.
[Legowelt](https://legowelt.org/jupiter-8-sample-pack/) offers JP-8
material without documenting a one-to-one correspondence to these
three factory addresses. A dry, identified note with known gate timing
remains necessary to estimate error against hardware.

## First controlled test

We compared two RF-8 renders of MIDI 60, velocity 96, each starting
from reset with a 4 s gate and 1 s of release at 48 kHz. This isolates
one uncertain setting per sound. A used the published RF-8 0.21.0
[panel reconstruction](factory_programs.md). B changed only one attack
using the matching address from the [cassette transfer](https://sunshine-jones.com/roland-factory-data-cassettes/).
The transfer is control data. Its record order and checksums cannot
establish that it contains the programs heard in a particular recording.

| Program | Control and cassette byte | A → B command (decimal) | A → B result |
| --- | --- | --- | --- |
| 31 Lo Strings | ENV 2 attack, 0x16 | 178 → 213 | RMS rise 555 → 1,685 ms |
| 35 Lo Brass | ENV 1 attack, 0x13 | 132 → 123 | Relative treble in the first 50 ms −27.94 → −24.12 dB |
| 11 Neg Sync | ENV 1 attack, 0x13 | 154 → 161 | Lowest centroid during the first second in the 300–350 → 400–450 ms window |

To reproduce B, invert the [loaded track](../src/module_controller/panel.rs)
at the archive code and set the parameter after loading the preset.
Use index 24 at 0.77399269 for 31, index 20 at 0.26686877 for 35 or
index 20 at 0.43828169 for 11. Reset before sending the gate. These
settings are experimental. The shipped bank and circuit coefficients
remain unchanged.

For 31, verify the program version and ENV 2 timing before fitting
amplifier gain. For 35, compare the early high-frequency burst separately
from the amplitude envelope. For 11, compare the inverted filter sweep
during the first second and the delayed modulation after 2.6 s separately.
Repeat with keys 48 and 72 to distinguish key tracking from a common trim.

## Running the comparison

From the repository root, use a new output directory on every run.
Without a reference the tool writes RF-8 audio and leaves reference
columns empty. The fourth argument is the destination.

```sh
cargo run --locked --release --example compare_program -- 31 60 4000 target/strings
cargo run --locked --release --example compare_program -- 35 60 4000 target/brass
cargo run --locked --release --example compare_program -- 11 60 4000 target/sync
```

For a matching 48 kHz reference with 100 ms of pre-roll, for example,
supply the original file and the zero-based frame of the gate edge.

```sh
cargo run --locked --release --example compare_program -- 31 60 4000 target/paired captures/jp-31.wav 4800
```

- Input is a mono or stereo WAV at 32–192 kHz. Stereo uses the left
  channel. RF-8 renders at the reference rate. Preserve one second
  after release. Record the gate onset independently. Aligning to an
  amplitude threshold would obscure slow attacks.
- The output WAV contains only RF-8. Peak and RMS values retain absolute
  gain. A gate-level offset is removed only in the relative level error.
  Differences in the CSV use RF-8 minus the supplied file.
- Rise is the time between first crossings of 10% and 90% of the largest
  5 ms gate RMS. Beating can move either crossing. The result describes
  the combined output of the entire signal path. A single 5 ms bin limits resolution.
- The trace uses consecutive 50 ms windows. Frequency estimates use Hann
  weighting and a power-weighted centroid over 40 Hz–12 kHz. Treble is
  the fraction of that power at or above 2 kHz in dB. Spectral fields
  are blank more than 50 dB below gate RMS. Levels have a −120 dB floor.
- A half-gain 24-bit stereo fixture with 4,800 leading frames produced
  a −6.021 dB gate shift and the same rise. Replaying the model WAV
  produced zero differences. Truncated input, unknown program numbers
  and existing output directories were rejected. The 64-program survey
  matched its previous output byte for byte.
