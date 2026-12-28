//! Local frequency and decay searches. Each trial solves the linear coefficients anew.
use crate::edges::Cycle;
use std::f64::consts::TAU;

#[derive(Debug)]
pub struct Fit<const N: usize> {
    pub parameter: f64,
    pub coefficients: [f64; N],
    pub residual: f64,
}

// The independent columns are bounded over the fixed 6.7 s window.
// Accumulate normal equations, then eliminate using the positive diagonal.
fn solve<const N: usize>(
    cycles: &[Cycle],
    parameter: f64,
    basis: impl Fn(&Cycle) -> ([f64; N], f64),
) -> Fit<N> {
    let mut normal = [[0.; N]; N];
    let mut rhs = [0.; N];
    let mut energy = 0.;
    for cycle in cycles {
        let (row, value) = basis(cycle);
        energy += value * value;
        for i in 0..N {
            rhs[i] += row[i] * value;
            for j in 0..N {
                normal[i][j] += row[i] * row[j];
            }
        }
    }
    let mut coefficients = rhs;
    for i in 0..N {
        let divisor = normal[i][i];
        assert!(divisor > 1e-10);
        coefficients[i] /= divisor;
        for entry in &mut normal[i][i..] {
            *entry /= divisor;
        }
        let pivot = normal[i];
        for k in 0..N {
            if k == i {
                continue;
            }
            let scale = normal[k][i];
            coefficients[k] -= scale * coefficients[i];
            for (entry, weight) in normal[k].iter_mut().zip(pivot) {
                *entry -= scale * weight;
            }
        }
    }
    let explained = coefficients
        .iter()
        .zip(rhs)
        .map(|(c, r)| c * r)
        .sum::<f64>();
    Fit {
        parameter,
        coefficients,
        residual: ((energy - explained).max(0.) / cycles.len() as f64).sqrt(),
    }
}

fn search<const N: usize>(low: f64, high: f64, trial: impl Fn(f64) -> Fit<N>) -> Fit<N> {
    let mut best = trial(low);
    let mut center = (low + high) * 0.5;
    let mut radius = (high - low) * 0.5;
    for _ in 0..4 {
        for index in -20..=20 {
            let parameter = center + radius * index as f64 / 20.;
            if !(low..=high).contains(&parameter) {
                continue;
            }
            let candidate = trial(parameter);
            if candidate.residual < best.residual {
                best = candidate;
            }
        }
        center = best.parameter;
        radius /= 20.;
    }
    best
}

pub fn width_recovery(cycles: &[Cycle]) -> Fit<2> {
    search(1., 4., |tau| {
        solve(cycles, tau, |c| ([1., -(-c.seconds / tau).exp()], c.duty))
    })
}

impl Fit<2> {
    pub fn error_against(&self, cycles: &[Cycle]) -> f64 {
        let [end, span] = self.coefficients;
        let error = cycles
            .iter()
            .map(|c| (c.duty - end + span * (-c.seconds / self.parameter).exp()).powi(2));
        (error.sum::<f64>() / cycles.len() as f64).sqrt()
    }
}

pub fn vibrato(cycles: &[Cycle]) -> Fit<4> {
    search(5.5, 6.5, |hz| {
        solve(cycles, hz, |c| {
            let (sin, cos) = (TAU * hz * c.seconds).sin_cos();
            ([sin, cos, 1., c.seconds], c.cents)
        })
    })
}

pub fn periodic_width(cycles: &[Cycle]) -> Fit<3> {
    search(0.10, 0.20, |hz| {
        solve(cycles, hz, |c| {
            let (sin, cos) = (TAU * hz * c.seconds).sin_cos();
            ([sin, cos, 1.], c.duty)
        })
    })
}

impl<const N: usize> Fit<N> {
    pub fn amplitude(&self) -> f64 {
        self.coefficients[0].hypot(self.coefficients[1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separates_decay_from_pitch_modulation_with_drift() {
        let mut cycles: Vec<_> = (10..880)
            .map(|i| {
                let seconds = i as f64 / 131.;
                Cycle {
                    seconds,
                    duty: 0.5 - 0.37 * (-seconds / 2.34).exp(),
                    cents: -4. + 0.25 * seconds + 13. * (TAU * 6.071 * seconds + 1.2).sin(),
                }
            })
            .collect();
        let decay = width_recovery(&cycles);
        assert!((decay.parameter - 2.34).abs() < 0.0001 && decay.error_against(&cycles) < 1e-5);
        let pitch = vibrato(&cycles);
        assert!((pitch.parameter - 6.071).abs() < 1e-5 && (pitch.amplitude() - 13.).abs() < 1e-4);
        for cycle in &mut cycles {
            cycle.duty = 0.30 + 0.18 * (TAU * 0.152 * cycle.seconds - 0.7).sin();
        }
        let width = periodic_width(&cycles);
        assert!((width.parameter - 0.152).abs() < 1e-5 && (width.amplitude() - 0.18).abs() < 1e-5);
    }
}
