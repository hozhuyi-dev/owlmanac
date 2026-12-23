//! What a test somewhere is worth. Everything is a logarithm, as far from the best these numbers are
//! too small to compare otherwise.

use std::f64::consts::{SQRT_2, TAU};

/// Where a surface is thought to be: its height, and the standard deviation of the doubt about it.
pub type Guess = (f64, f64);

/// Expected improvement: how much lower than the best so far a test there is likely to be, counting a
/// higher result as no improvement. It's large where the surface is low, and where it's in doubt.
pub fn log_expected_improvement(best: f64, (height, doubt): Guess) -> f64 {
    if doubt <= 0.0 {
        return (best - height).max(0.0).ln();
    }
    let z = (best - height) / doubt;
    let log_bell = -z * z / 2.0 - TAU.sqrt().ln();
    if z < -5.0 {
        // The two terms below nearly cancel this far out; this is what's left of them.
        return doubt.ln() + log_bell - (z * z + 3.0).ln();
    }
    (doubt * (z * below(z) + log_bell.exp())).ln()
}

/// The chance that the surface is below a level there.
pub fn log_chance_below(level: f64, (height, doubt): Guess) -> f64 {
    let z = (level - height) / doubt.max(1e-9);
    if z < -5.0 {
        return -z * z / 2.0 - (-z * TAU.sqrt()).ln() - (1.0 / (z * z)).ln_1p();
    }
    below(z).ln()
}

/// The chance that a bell curve gives less than `z`.
fn below(z: f64) -> f64 {
    let tail = erfc(z.abs() / SQRT_2) / 2.0;
    if z < 0.0 { tail } else { 1.0 - tail }
}

/// The complementary error function for x ≥ 0, to about 1 part in 10⁷ (Numerical Recipes' `erfcc`).
fn erfc(x: f64) -> f64 {
    const TERMS: [f64; 10] = [
        -1.26551223,
        1.00002368,
        0.37409196,
        0.09678418,
        -0.18628806,
        0.27886807,
        -1.13520398,
        1.48851587,
        -0.82215223,
        0.17087277,
    ];
    let t = 1.0 / (1.0 + 0.5 * x);
    let sum = TERMS.iter().rev().fold(0.0, |sum, term| sum * t + term);
    t * (-x * x + sum).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_known_values() {
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-6, "{a} is not {b}");
        near(below(1.0), 0.841_344_746);
        near(below(-2.0), 0.022_750_132);
        // At the best so far, all it has is its doubt: σ/√2π.
        near(
            log_expected_improvement(3.0, (3.0, 2.0)).exp(),
            0.797_884_561,
        );
        near(log_expected_improvement(3.0, (1.0, 0.0)).exp(), 2.0);
        near(log_chance_below(1.0, (0.95, 0.05)).exp(), 0.841_344_746);
    }

    #[test]
    fn falls_steadily_far_from_the_best() {
        let falls = |of: &dyn Fn(f64) -> f64| {
            let values: Vec<f64> = (0..400).map(|at| of(at as f64 * 0.1)).collect();
            assert!(values.windows(2).all(|pair| pair[1] < pair[0]) && values[399].is_finite());
        };
        falls(&|height| log_expected_improvement(0.0, (height, 1.0)));
        falls(&|height| log_chance_below(0.0, (height, 1.0)));
    }
}
