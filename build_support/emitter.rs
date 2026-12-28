pub const THERMAL_VOLTS: f64 = 8.617_333_262e-5 * 298.15;
// Approximate alpha as one. Assume 600 mV at 100 microamps at room temperature.
pub fn emitter_current(available: impl Fn(f64) -> f64) -> f64 {
    let mut low = 0.;
    let mut high = 1.;
    for _ in 0..52 {
        let volts = 0.5 * (low + high);
        let current = 100e-6 * ((volts - 0.6) / THERMAL_VOLTS).exp();
        if current < available(volts) {
            low = volts;
        } else {
            high = volts;
        }
    }
    available(high).max(0.)
}
