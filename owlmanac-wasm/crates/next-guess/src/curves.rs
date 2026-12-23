//! Landscapes drawn at random from what a Gaussian process expects: nearby designs cost alike, and the
//! tests are met. The engine never needs them, as their middle and spread have a formula (`gaussian.rs`);
//! they're here to show what that formula stands for.

use crate::cholesky::Cholesky;
use crate::gaussian::alike;
use crate::random::Rng;

/// What's expected before any test.
#[derive(Clone, Debug)]
pub struct Expectation {
    pub mean: f64,
    /// The standard deviation around it.
    pub spread: f64,
    /// As in `Settings`.
    pub lengths: Vec<f64>,
}

/// Lets two points be in the same place without the arithmetic failing.
const SLACK: f64 = 1e-7;

/// `count` landscapes, each as its heights at the `asked` points. Each is first drawn without regard to
/// the tests, then bent to meet them (Matheron's rule), so one seed gives the same landscapes whatever
/// the tests: adding one only bends them.
pub fn curves(
    expected: &Expectation,
    tests: &[Vec<f64>],
    values: &[f64],
    asked: &[Vec<f64>],
    count: usize,
    seed: u64,
) -> Option<Vec<Vec<f64>>> {
    let alike = |a: &[f64], b: &[f64]| alike(a, b, &expected.lengths);
    let slack = |row: usize, column: usize| if row == column { SLACK } else { 0.0 };
    let all: Vec<&Vec<f64>> = asked.iter().chain(tests).collect();
    let everywhere = Cholesky::new(all.len(), |row, column| {
        alike(all[row], all[column]) + slack(row, column)
    })?;
    let at_tests = Cholesky::new(tests.len(), |row, column| {
        alike(&tests[row], &tests[column]) + slack(row, column)
    })?;

    let curve = |at: usize| {
        let mut rng = Rng::new(seed.wrapping_add(at as u64));
        let drawn = everywhere.times(&(0..all.len()).map(|_| rng.normal()).collect::<Vec<_>>());
        let (free, at_test) = drawn.split_at(asked.len());
        let missed = values
            .iter()
            .zip(at_test)
            .map(|(value, drawn)| (value - expected.mean) / expected.spread - drawn)
            .collect();
        let pull = at_tests.solve(missed);
        asked
            .iter()
            .zip(free)
            .map(|(point, free)| {
                let bend: f64 = tests
                    .iter()
                    .zip(&pull)
                    .map(|(test, pull)| alike(point, test) * pull)
                    .sum();
                expected.mean + expected.spread * (free + bend)
            })
            .collect()
    };
    Some((0..count).map(curve).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gaussian::{Gaussian, Settings};

    fn expected() -> Expectation {
        Expectation {
            mean: 10.0,
            spread: 2.0,
            lengths: vec![0.3],
        }
    }

    #[test]
    fn meets_its_tests_and_bends_only_near_them() {
        let asked: Vec<Vec<f64>> = (0..=40).map(|at| vec![f64::from(at) / 40.0]).collect();
        let free = curves(&expected(), &[], &[], &asked, 5, 1).unwrap();
        let met = curves(&expected(), &[vec![0.0]], &[13.0], &asked, 5, 1).unwrap();
        for (free, met) in free.iter().zip(&met) {
            assert!((met[0] - 13.0).abs() < 0.01, "{}", met[0]);
            assert!((met[40] - free[40]).abs() < 0.1);
        }
    }

    /// The formula's middle and doubt are those of very many curves.
    #[test]
    fn agrees_with_the_surface() {
        let tests = vec![vec![0.1], vec![0.45], vec![0.8]];
        let values = [9.0, 12.0, 10.5];
        let settings = Settings {
            lengths: vec![0.3],
            bumps: SLACK,
        };
        let surface = Gaussian::new(&tests, &values, settings).unwrap();
        let (mean, spread) = surface.expected();
        let expected = Expectation {
            mean,
            spread,
            lengths: vec![0.3],
        };
        let asked = vec![vec![0.3], vec![0.6], vec![1.0]];
        let drawn = curves(&expected, &tests, &values, &asked, 20_000, 3).unwrap();
        for (at, point) in asked.iter().enumerate() {
            let heights: Vec<f64> = drawn.iter().map(|curve| curve[at]).collect();
            let middle = heights.iter().sum::<f64>() / heights.len() as f64;
            let off: f64 = heights.iter().map(|height| (height - middle).powi(2)).sum();
            let doubt = (off / heights.len() as f64).sqrt();
            let (height, sure) = surface.at(point);
            assert!((middle - height).abs() < 0.03 * spread, "{middle} {height}");
            assert!((doubt / sure - 1.0).abs() < 0.03, "{doubt} {sure}");
        }
    }
}
