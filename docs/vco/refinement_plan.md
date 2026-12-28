# VCO experiment 002 • acceptance plan

Use the same late board and source scans as [experiment 001](experiment_plan.md).
Baseline 788f3ed. No physical unit, verified ROM or captured control codes.
Keep the calibrated service endpoints from experiment 001. Tests cover the
nominal reduced model only. Retain negative results and separate local
integration errors from long-term agreement.

- Reconstruct the LOW offset independently of the two third-party estimates.
  Check keyboard independence, all four footages, fine and pitch modulation,
  master tune, and recall of an explicit 2 Hz setting. Allow half a pitch
  DAC step plus 0.01 cent against the nominal resistor calculation.
- Check panel LFO depth against service section 22. Preserve numeric values
  for previous programs. Check section 24 noise for lower high-frequency
  content in LOW, bounded peaks, separate controller streams and repeatability.
- Fit the diode law to the ROHM 25 °C graph before testing the audio level.
  Require less than 5 nA residual at the junction on an off-grid sweep.
  Report any disagreement with the ±5 V drawing. Do not rescale to hide it.
- Compare a single coupled time step with an independent fine integration
  of the reduced pitch, charge and shaper equations. Exercise resets inside
  the interval, pitch movement, pulses, ramps and sine. Use 44.1, 48 and
  96 kHz, fixed initial states and no alignment. Require less than 2 mV peak
  master pitch state error and 0.001 cycle peak master phase error. Report
  the effect of omitting the feedback correction. Check convergence by
  doubling the reference resolution.
- Re-run the native and Wasm checks, including the original clock test and
  both eight-voice stress scenes from experiment 001. Require throughput
  ratio below one locally. Verify the packed plugin and clean temporary files.
