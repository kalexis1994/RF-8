//! Provisional 1S2473 fit shared by the LFO shaper, noise generator and VCA.
pub fn current_amps(volts: f64) -> f64 {
    let slope = (0.455890 - 0.355913) / (32.9802_f64 / 4.45257).ln();
    let leakage = 4.45257e-6 / (0.355913 / slope).exp_m1();
    leakage * (volts / slope).exp_m1()
}
