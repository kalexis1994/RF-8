//! Offline IC13A sensitivity calculation, independent of the audio path.
//! Component readings and scope limits are documented in docs/vco/hardware_evidence.md.

const GAIN: f64 = 1. + 100e3 / 10e3;
const BENCH_LOW: (f64, f64) = (0.355913, 4.45257e-6);
const BENCH_HIGH: (f64, f64) = (0.455890, 32.9802e-6);

fn exponential_pair(low: (f64, f64), high: (f64, f64)) -> impl Fn(f64) -> f64 {
    let slope_volts = (high.0 - low.0) / (high.1 / low.1).ln();
    let saturation_amperes = low.1 * (-low.0 / slope_volts).exp();
    move |volts| 2. * saturation_amperes * (volts / slope_volts).sinh()
}

fn resistor_current(fold_volts: f64, junction_volts: f64) -> f64 {
    (fold_volts - junction_volts) / 120e3 - (15. + junction_volts) / 240e3 - junction_volts / 47e3
}

fn fold_minimum(junction_volts: f64) -> f64 {
    // At the crossover TR11A collector and emitter voltages coincide
    // in the ideal saturation model, bringing R77A into the node balance.
    (15. / 15e3 + junction_volts / 120e3) / (1. / 15e3 + 1. / 39e3 + 1. / 120e3 + 1. / 10e3)
}

fn swing(label: &str, pair_current: impl Fn(f64) -> f64) -> f64 {
    let [minimum, maximum] = [-1., 1.].map(|sign| {
        // Bracket the junction at both ends of the ramp fold using only
        // the measured low-current voltage interval, even for the ROHM fit.
        let balance = |magnitude: f64| {
            let junction = sign * magnitude;
            let fold = if sign > 0. {
                10.
            } else {
                fold_minimum(junction)
            };
            sign * (resistor_current(fold, junction) - pair_current(junction))
        };
        let (mut lower, mut upper) = (BENCH_LOW.0, BENCH_HIGH.0);
        assert!(balance(lower) > 0. && balance(upper) < 0.);
        for _ in 0..50 {
            let midpoint = (lower + upper) / 2.;
            if balance(midpoint) > 0. {
                lower = midpoint;
            } else {
                upper = midpoint;
            }
        }
        let root = (lower + upper) / 2.;
        assert!(balance(root).abs() < 1e-12);
        GAIN * sign * root
    });
    let span = maximum - minimum;
    println!("{label}   {minimum:.4} to {maximum:.4} V   {span:.4} Vpp");
    span
}

fn main() {
    let baseline = swing(
        "RF-8 0.4.0      ",
        exponential_pair((0.535, 200e-6), (0.615, 1e-3)),
    );
    let bench = exponential_pair(BENCH_LOW, BENCH_HIGH);
    let alternative = swing("Bench log fit   ", &bench);
    swing("Bench chord     ", |volts| {
        let position = (volts.abs() - BENCH_LOW.0) / (BENCH_HIGH.0 - BENCH_LOW.0);
        volts.signum() * (BENCH_LOW.1 + position * (BENCH_HIGH.1 - BENCH_LOW.1))
    });
    // Check how sensitive the inference is to excluding the two lowest
    // nonzero readings. The higher-current fit extrapolates to this node.
    swing(
        "Bench high fit  ",
        exponential_pair((0.517776, 141.319e-6), (0.609267, 1024.69e-6)),
    );
    let junction = 5. / GAIN;
    println!(
        "Change vs RF-8 {:+.3} dB",
        20. * (alternative / baseline).log10()
    );
    println!(
        "At +5 V output, available {:.3} uA, bench fit {:.3} uA",
        resistor_current(10., junction) * 1e6,
        bench(junction) * 1e6
    );
}
