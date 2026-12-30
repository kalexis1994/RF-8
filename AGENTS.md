# RF-8 contributor instructions

These rules apply throughout the repository, including generated source, tests, tools and documentation.

## Language and naming

- Write source code, comments, identifiers, UI copy, documentation, file and directory names, and commit messages in English.
- Use intention-revealing names for variables, functions, types, modules, files and folders. Prefer verbs for actions and domain nouns for data. Keep established terms such as VCO, VCF, MIDI and ADSR where useful.
- Name units and signal domains explicitly when confusion is possible, for example `sample_rate_hz`, `phase_cycles` and `pitch_bend_semitones`.

## Architecture

- Prefer Rust for the engine, state, tooling, data validation and tests. Keep browser and platform glue small.
- Give each file one clear responsibility. Split by cohesive behavior before a file becomes a monolith. Avoid arbitrary line limits, tangled control flow and duplicate logic.
- Keep the DSP independent of RackForge, UI, storage and device APIs. Expose narrow interfaces so components can be reused and tested in isolation.
- Keep parameter IDs, indices, preset IDs and serialized state stable. Provide a migration and regression tests for incompatible changes.
- Avoid allocations, locks, blocking I/O and logging on the audio thread. Bound resource use and handle invalid inputs explicitly.
- Document the source and revision of circuit assumptions. Distinguish observed behavior, simulation and estimates. Keep external manuals and recordings outside Git.

## Verification

- Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test --locked`.
- Rebuild the Wasm package and check it with RackForge after changes affecting the plugin. Test the behaviors changed, including invalid inputs and cross-block MIDI timing where applicable.
- Deliver listening comparisons as WAV files. Play the reference excerpt first (A), leave a silent gap, then play the corresponding RF-8 render (B).
- Keep the original host regression in `integration/rackforge-core` as a reference fixture. Keep generated build products and private files out of commits.

## Repository housekeeping

- Review disk usage and staged changes at the end of each milestone. Remove obsolete development artifacts after verification and report meaningful space savings.
- Let Cargo create `target/` on the first build or test so it initializes its cache marker before other tools write there.
- Keep temporary renders, test installations and build caches in the project-local `target/` directory. Keep reusable tools, unique captures, reference originals and delivered packages outside that directory. Check for an existing local reference before downloading another copy.
- Inspect the resolved build directory and preview cleanup with `cargo clean --target-dir ./target --dry-run`. When the contents are disposable and no RF-8 build is running, use `cargo clean --target-dir ./target` to reclaim space. Reuse incremental builds during active development.
- Preserve source, user changes, measurement evidence and delivered versions. Verify duplicates by content before removing them. Avoid broad cleans of ignored files, shared caches or sibling repositories.
