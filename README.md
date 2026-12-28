# RF-8

RF-8 is a RackForge instrument inspired by the Roland Jupiter-8.

This repository currently preserves a MIDI clock integration test from the
RackForge host. The synth source, presets and compiled plugin are still missing.
This checkout cannot build the instrument.

## MIDI clock integration

[rf8_midi_clock.rs](integration/rackforge-core/rf8_midi_clock.rs) comes from
the RackForge `midi-clock-ingress` worktree. It compares audio rendered with
native MIDI clock against audio rendered with equivalent gates on CC 119.
It expects the `arp-din` preset and the `arp-clock` parameter.

To run the test, use a compatible RackForge checkout with MIDI clock support
and an unpacked RF-8 package (0.1.37 or later). Place the test in
`crates/rackforge-core/tests/` in that checkout. From the RackForge root,
set `RF8_CLOCK_PACKAGE` to the unpacked package directory and run

```sh
cargo test -p rackforge-core --test rf8_midi_clock -- --ignored
```

## Source control

Track source code, build scripts, Cargo manifests and lockfile, tests,
documentation, and original presets and UI assets. Keep local recordings,
third-party ROMs, device dumps, credentials and generated packages out of Git.
