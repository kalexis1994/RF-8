# Filter experiment 001 • late JP-8

Start from RF-8 8e73e83. Use the second edition module drawing on p. 12,
the later controller on p. 36 and the late adjustment values on pp. 27
and 29. Treat clone datasheets and other synths as secondary evidence.
Keep patch IDs, parameter ranges, state and oscillator transfers intact.

1. Trace IC26A, IC25A, IC27A and the two output taps. Predict small-signal
   complex gain independently from component values. Check both slopes,
   passband loss and input compensation at multiple resonances. Require
   magnitude errors under 0.25 dB and phase errors under 2 degrees for
   test frequencies up to 4 kHz at 48 kHz. Include the coupling capacitors.
2. Separate the resonating bench trim from the production feedback bound.
   Check C2 to C4, late width ratio, ENV depth and 442 Hz tuning. Report
   discrepancies against the section 17 drawing and the section 23 LFO
   illustration rather than treating them as calibrated voltage traces.
3. Compare nonlinear state evolution with an independent continuous-time
   solver. Check subdivision, slope switching, high drive, fast modulation,
   extremes at supported host rates and finite outputs. Check idle voices,
   note stealing, patch recall and block boundaries.
4. Run the native suite, build Wasm and verify installation, MIDI clock and
   throughput with eight notes. Keep temporary outputs in target.
