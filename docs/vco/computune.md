# Computune on the late JP-8

## Evidence and limits

The [owner's manual, pp. 2 and 9](https://cdn.roland.com/assets/media/pdf/JP-8_OM.pdf#page=10)
shows the red TUNE key beside Master Tune, describes a flashing lamp and
about three seconds of suspended operation on power-up, and recommends
another tune after about four minutes. The
[service adjustments, p. 24](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=24)
relate patch lamp duration to detuning. The
[January 1983 addendum, p. 39](https://www.synfo.nl/servicemanuals/Roland/JP-8_SERVICE_NOTES_2nd.pdf#page=39)
documents the revised 14-bit controller from serial 171700. It specifies
two power-on passes, one button pass and the order below.

| PATCH lamp | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Upper modules | A1 | A2 | B1 | B2 | C1 | C2 | D1 | D2 |
| Lower modules | E1 | E2 | F1 | F2 | G1 | G2 | H1 | H2 |

Each pass covers both rows regardless of key or assignment mode.
RF-8 models the later routine with both selectable converter resolutions.
The early 12-bit firmware, counter clock, detection thresholds and
iteration limits have yet to be verified.

## Measurement

The [calibration model](../../src/oscillator/calibration.rs) evaluates the
unmodulated log frequency of the individual physical core at 3 V (Kn24)
and 8 V (Kn84). It combines the bench transfer with the current die and
contact temperatures. The [two-point fit](controller_model.md) supplies a
new command slope and offset before DAC quantization and sample-and-hold.
The oscillator's forward slope and offset stay attached to its physical slot.
The first pass measures raw deviation. Subsequent passes use the previous
command to evaluate remaining error. A valid fit takes effect for that core
at its measurement step. Temperatures keep evolving after the fit.

These are analytical readings. The model does not count real zero crossings,
sample DAC settling transients or reconstruct firmware arithmetic. Master
tuning, range, bend, glide, modulation, sync and the low-frequency switch
are outside the reference measurement. Spread, measured post-tune residual
and flyback curvature retain their existing [post-tune meaning](thermal_and_reset.md).
A nominal factory board with Warm-up at zero needs no pitch correction.
Turning Warm-up off restores the bench inverse. No random errors are added.

## Timing and integration

The [sample clock](../../src/computune.rs) gives each oscillator 93.75 ms
plus an illustrative 0.5 ms per cent of the larger absolute endpoint error,
capped at 50 ms extra. A nominal pass takes 1.5 s. The TUNE lamp alternates
every two measurements. These timing choices need a recording of an original
panel with synchronized pitch measurements. RackForge polls panel state,
so a stalled host can miss lamp transitions. The panel interpolates a single
skipped step and restores the selected patch lamp at completion.

A new processor starts the cold scan once. Host resets and program changes
preserve the scan and calibration. An early MIDI note completes the remaining
startup measurements on its first frame to protect playback and offline
renders. The output stage can still emit its configured residual noise at idle.
Manual TUNE fades over 4 ms, clears held keys and the arpeggiator, and
ignores note attacks until the pass ends. Host edits remain available.
A fit outside the DAC range retains the previous coefficients and holds the
corresponding patch lamp. The hardware flashes MANUAL. RF-8 flashes the
TUNE legend and core identifier instead. Press TUNE to skip the faulty core.

The command at index 127 reads back zero. Read-only index 128 reports idle
(0), startup (1–32), manual (33–48) or a stopped core (49–64). Neither is
stored in a program. State v18 still occupies 512 bytes.

## Reproduction

Run `cargo test --locked computune` and `node --test plugin-ui/tests/bridge.mjs`.
The synthetic warm-board test uses 16 distinct profiles after a 300 s
thermal step of +12 °C. It checks keys 0–96 after quantization against
0.38 cent at 14 bits and 1.5 cents at 12 bits. These limits test the
simulation only. They are not measurements of an original instrument.
