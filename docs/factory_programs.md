# Jupiter-8 programs and comparison procedure

The factory bank contains 64 programs in panel order. The [additional sound sets](sound_sets.md) have their own banks. In PLAY, press the two
digits in sequence or use RackForge's program selector. The identifier
for 35 Lo Brass is `jp-35`. A fresh processor opens on 11 Neg Sync.
All entries select the later pitch interface and the scanned module
controllers in Whole mode. The eight development sounds have been
removed. Parameter indices and the v15 state layout are unchanged.

## Reading the source

The [original programming sheets hosted by SynthMania](https://www.synthmania.com/Roland%20Jupiter-8/Images/Roland%20Jupiter-8%20Factory%20patch%20sheets.pdf)
give a numbered index followed by one page per program. Program AB is on
PDF page 2 + 8 × (A − 1) + (B − 1). We aligned scans by panel section,
estimated fader heights, located switch marks and read knob angles. The
[table](../programs/factory.csv) retains the interpreted panel controls.
The [catalog](../package/metadata/presets.json) supplies display names.
The [translator](../build_support/factory.rs) checks all addresses at build
time. No scan, recording or cassette file is needed to compile RF-8.

Most continuous fields express 0–100 percent of travel, with noisy
marks near the ends snapped to the stop. The exceptions use the units
in their column names. Follow, sync, inversion and LOW use 1 for active.
The filter fields specify dB/octave and envelope number. VCO-2 range is
relative to 8 feet. Fine tuning is separate.

- Rate spans 0.05–40 Hz logarithmically. Delay spans 0–4 seconds.
  Vibrato uses an estimated cubic taper to 12 semitones. Tracking
  reaches 1.2. In 0.22.0 manual PWM follows the [bias current curve](controller/modulation_depth.md)
  from 50% toward the section 11 minimum.
- The two pitch ranges, fine tuning, mix and small modulation amounts
  need particular care when comparing recordings. The diagrams have
  limited resolution. A percent in the table expresses an estimate.
- Intervals on 71–75 use the named musical relationships. On 76 the
  starred ENV 1 sustain is estimated at 8% to approach a six-semitone
  offset with the selected pitch modulation. The fine mark on 75 and
  VCO-1 range on 88 were read as center and 8 feet respectively.
  The tremolo marks on 24, 42 and 61 are provisional.
- This bank reconstructs panel settings. Exact tape identity, revision,
  calibration, tuning drift and sonic equivalence remain unverified.

## Check the cassette independently

The [Sunshine Jones transfer](https://sunshine-jones.com/roland-factory-data-cassettes/)
contains a JP-8 data signal. Its ZIP has SHA-256
`491246cb41bb2017ca4f54f5c2d1c5d059b33c8bd372fc71233ff0d70fdf72c6`.
The [offline reader](../examples/inspect_cassette/main.rs) accepts this
specific 8-bit, mono, 5500 Hz PCM WAV layout. Extract the WAV locally.

```sh
cargo test --locked --example inspect_cassette
cargo run --quiet --locked --example inspect_cassette -- "local/Jupiter-8 Factory Patches.wav" > local/patch_bytes.csv
```

The reader discriminates the two tones, measures runs at 300 baud and
checks start, eight LSB-first data bits and two stop bits. The transfer
yielded 2,290 bytes. The reader checks the file header, 38-byte memory
record, 64 sequential 35-byte records, modulo-256 sums and end marker
before printing 28 decimal values per patch. Column suffixes are hex.
The framing is inferred from this file. Other capture rates, pilot
formats and file numbers may require a different reader.

The 64 records passed. A valid checksum establishes internal consistency.
It cannot link a record to a named sound. For example, on
[51 Train Chug](https://www.synthmania.com/Roland%20Jupiter-8/Images/Roland%20Jupiter-8%20Factory%20patch%20sheets.pdf#page=34)
the sheet shows noise on VCO-2 and high cross modulation. Under the
[Encore layout](https://www.encoreelectronics.com/jp8mk.pdf#page=23)
the transfer's byte 1A is 0x17 (VCO-2 ramp) and byte 05 is zero.
The origin of the discrepancy is unresolved. Keep the two sets separate
when matching recordings. The transfer also informs the
[controller operating ranges](controller/hardware_evidence.md).

## Reproduce a comparison

[Three-program attack study and paired WAV analysis](program_comparison.md)

```sh
cargo run --release --locked --example measure_factory -- 60 > local/levels.csv
```

The [Rust example](../examples/measure_factory.rs) resets the instrument
for each program. It plays MIDI key 60 at velocity 96 for one second,
then observes one second of release. Pass another key from 0 to 127 if
the hardware sample uses a different register. Output is mono at 48 kHz.
Peak covers the entire two seconds. The three RMS windows cover attack,
late gate and release in linear full-scale units. Some patches take longer
than this gate to develop. Some tails continue beyond the last window.

Start with 31 Lo Strings for attack and beating, 35 Lo Brass for filter
motion and 11 Neg Sync for sync and envelope routing. Match octave,
tuning, note length and output level. Preserve the dry gain and match a
separate copy for timbre comparisons. [SynthMania’s listening examples](https://www.synthmania.com/jupiter-8.htm)
include light reverb. They can help identify a program, but decay, noise
floor and exact level require dry recordings with a known playing protocol.

The installed Wasm passed 192 save, reload and render comparisons
(64 programs at 44.1, 48 and 96 kHz). The RackForge clock regression
uses 36 Hi Brass with the arpeggiator enabled explicitly. In a local
eight-voice run of 1,000 blocks of 128 frames, the host reported
real-time ratios of 0.454 on 31 and 0.499 on 35. These are run averages.
They do not bound individual block time.
