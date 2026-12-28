//! Sheet 36 TR21 and sheet 12 TR14A. Solve junction currents once per build.
use crate::emitter::emitter_current;

fn normalized_current(series_ohms: f64) -> [f64; 256] {
    let current = |code: usize| {
        let volts = 5. * code as f64 / 256.;
        emitter_current(|drop| (volts - drop) / series_ohms)
    };
    let maximum = current(255);
    std::array::from_fn(|code| current(code) / maximum)
}

fn pwm_curve() -> &'static [f64; 256] {
    static CURVE: std::sync::LazyLock<[f64; 256]> =
        std::sync::LazyLock::new(|| normalized_current(4. * 1e3 + 22e3 + 5e3));
    &CURVE
}

pub fn manual_width(position: f64) -> f64 {
    let code = (position * 255.).round() as usize;
    0.5 - crate::pulse_width::PWM_SPAN * pwm_curve()[code]
}

pub fn tables() -> String {
    // R116 + centered VR6. C22 feeds four identical PWM branches per board,
    // so R114 contributes four times its value to each branch at equilibrium.
    let vibrato = normalized_current(10e3 + 5e3);
    let pwm = pwm_curve();
    format!("static VIBRATO: [f64;256] = {vibrato:?};\nstatic PWM: [f64;256] = {pwm:?};")
}
