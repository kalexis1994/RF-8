# Thermal and reset experiment

Keep the existing shaper and neutral presets as controls. Use module drawing
12 and the warm-up and tuning procedures on pages 25 and 39 of the second
edition service notes. Treat heating rates, residual pitch errors and
flyback duration as experimental inputs until bench traces exist.

- Compare the temperature coefficient of each 3046 divider with the slope
  required by absolute temperature. Check cold start, sensor lag, a 30-minute
  soak, cooling and equal elapsed time at different update rates.
- Track eight dual-voice arrays and sixteen sensor contacts. Check that all
  residuals have fixed physical identities, zero ensemble mean and a bounded
  peak. Preserve the two-point tuning calibration independently.
- Integrate the rising and falling capacitor voltages analytically. Compare
  partial, repeated and synchronized returns with an independent numerical
  reference. Verify the period at service frequencies and several host rates.
- Exercise state migration, resets, block splits, automation and extreme FM.
  Check the built package in RackForge before removing temporary outputs.
