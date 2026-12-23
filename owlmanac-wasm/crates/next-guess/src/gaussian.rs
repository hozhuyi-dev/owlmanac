//! A Gaussian process: a guess at the whole landscape from a few tests, and how unsure it is at every
//! point. Nearby designs are expected to cost alike, and how fast that fades is learnt separately for
//! each parameter.

use crate::cholesky::{Cholesky, dot};
use crate::minimise::minimise;

/// What the landscape is like, learnt from the tests.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// For each parameter, on the unit cube, how far apart designs must be before they say little
    /// about each other. Long means the parameter hardly matters.
    pub lengths: Vec<f64>,
    /// How bumpy the landscape is, as a share of its overall variance: what the surface may miss each
    /// test by instead of bending to meet it.
    pub bumps: f64,
}

pub struct Gaussian {
    settings: Settings,
    points: Vec<Vec<f64>>,
    factor: Cholesky,
    mean: f64,
    variance: f64,
    weights: Vec<f64>,
    log_likelihood: f64,
}

/// What each setting is expected to be before any tests, as the middle and spread of its logarithm.
/// With a handful of tests many settings explain them equally well; this picks the unsurprising ones.
const LENGTH: (f64, f64) = (-0.7, 1.0);
const BUMPS: (f64, f64) = (-6.0, 1.5);
const LENGTHS: (f64, f64) = (0.03, 30.0);
const LEAST_BUMPS: f64 = 1e-6;
/// Settings whose log-likelihoods differ by less than this explain the tests equally well.
const CLOSE: f64 = 0.01;

impl Gaussian {
    /// The surface through these tests, given what the landscape is like. None if two tests are in the
    /// same place, or as good as.
    pub fn new(points: &[Vec<f64>], values: &[f64], settings: Settings) -> Option<Self> {
        let count = points.len();
        let factor = Cholesky::new(count, |row, column| {
            let own = if row == column { settings.bumps } else { 0.0 };
            alike(&points[row], &points[column], &settings.lengths) + own
        })?;
        // The mean and variance that make these tests likeliest have a formula, so only the rest is
        // searched for.
        let ones = factor.solve(vec![1.0; count]);
        let mean = dot(&ones, values) / ones.iter().sum::<f64>();
        let off: Vec<f64> = values.iter().map(|value| value - mean).collect();
        let weights = factor.solve(off.clone());
        let variance = (dot(&off, &weights) / count as f64).max(1e-12);
        let log_likelihood = -0.5
            * (count as f64 * ((std::f64::consts::TAU * variance).ln() + 1.0)
                + factor.log_determinant());
        Some(Self {
            settings,
            points: points.to_vec(),
            factor,
            mean,
            variance,
            weights,
            log_likelihood,
        })
    }

    /// Learns what the landscape is like from the tests, then passes the surface through them.
    /// `before` is what was learnt last time, a good place to start looking.
    pub fn fit(points: &[Vec<f64>], values: &[f64], before: Option<&Settings>) -> Option<Self> {
        let size = points.first()?.len();
        let read = |logs: &[f64]| Settings {
            lengths: logs[..size]
                .iter()
                .map(|log| log.exp().clamp(LENGTHS.0, LENGTHS.1))
                .collect(),
            bumps: logs[size].exp().clamp(LEAST_BUMPS, 1.0),
        };
        let surprise = |logs: &[f64]| {
            let odd =
                |log: f64, (middle, spread): (f64, f64)| ((log - middle) / spread).powi(2) / 2.0;
            let prior = logs[..size]
                .iter()
                .map(|&log| odd(log, LENGTH))
                .sum::<f64>()
                + odd(logs[size], BUMPS);
            Self::new(points, values, read(logs))
                .map_or(f64::INFINITY, |fit| prior - fit.log_likelihood)
        };
        let mut usual = vec![LENGTH.0; size];
        usual.push(BUMPS.0);
        let last = before.map(|settings| {
            let mut logs: Vec<f64> = settings.lengths.iter().map(|length| length.ln()).collect();
            logs.push(settings.bumps.ln());
            logs
        });
        let (logs, _) = std::iter::once(usual)
            .chain(last)
            .map(|start| minimise(&start, 0.7, 40 * (size + 1), CLOSE, surprise))
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        Self::new(points, values, read(&logs))
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn log_likelihood(&self) -> f64 {
        self.log_likelihood
    }

    /// What it expects far from any test: the mean, and the standard deviation around it.
    pub fn expected(&self) -> (f64, f64) {
        (self.mean, self.variance.sqrt())
    }

    /// The surface's height at a point, and the standard deviation of the doubt about it.
    pub fn at(&self, point: &[f64]) -> (f64, f64) {
        let near: Vec<f64> = self
            .points
            .iter()
            .map(|other| alike(point, other, &self.settings.lengths))
            .collect();
        let height = self.mean + dot(&near, &self.weights);
        let known = self.factor.half_solve(near);
        let doubt = (1.0 - dot(&known, &known)).max(0.0) * self.variance;
        (height, doubt.sqrt())
    }
}

/// How alike two designs' costs are expected to be, from 1 at the same point down to 0: the Matérn
/// 5/2 kernel, smooth but not unnaturally so.
pub fn alike(a: &[f64], b: &[f64], lengths: &[f64]) -> f64 {
    let mut squared = 0.0;
    for ((a, b), length) in a.iter().zip(b).zip(lengths) {
        let apart = (a - b) / length;
        squared += apart * apart;
    }
    let r = (5.0 * squared).sqrt();
    (1.0 + r + r * r / 3.0) * (-r).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(count: usize) -> Vec<Vec<f64>> {
        (0..count)
            .map(|at| vec![at as f64 / (count - 1) as f64])
            .collect()
    }

    #[test]
    fn passes_through_its_tests_and_doubts_the_gaps() {
        let points = vec![vec![0.0], vec![0.3], vec![1.0]];
        let settings = Settings {
            lengths: vec![0.3],
            bumps: 1e-8,
        };
        let surface = Gaussian::new(&points, &[1.0, -2.0, 4.0], settings).unwrap();
        let (height, doubt) = surface.at(&[0.3]);
        assert!((height + 2.0).abs() < 1e-5 && doubt < 1e-3);
        assert!(surface.at(&[0.65]).1 > 10.0 * surface.at(&[0.31]).1);
    }

    #[test]
    fn learns_which_parameter_matters() {
        let points: Vec<Vec<f64>> = (0..5)
            .flat_map(|i| (0..5).map(move |j| vec![i as f64 / 4.0, j as f64 / 4.0]))
            .collect();
        let values: Vec<f64> = points.iter().map(|p| (6.0 * p[0]).sin()).collect();
        let lengths = &Gaussian::fit(&points, &values, None)
            .unwrap()
            .settings
            .lengths;
        assert!(lengths[1] > 3.0 * lengths[0], "{lengths:?}");
    }

    #[test]
    fn smooths_over_bumps() {
        let points = line(30);
        let bump = |at: usize| if at.is_multiple_of(2) { 0.05 } else { -0.05 };
        let values: Vec<f64> = points
            .iter()
            .enumerate()
            .map(|(at, p)| (p[0] - 0.4).powi(2) * 4.0 + bump(at))
            .collect();
        let surface = Gaussian::fit(&points, &values, None).unwrap();
        assert!(
            (surface.at(&[0.4]).0).abs() < 0.04,
            "{}",
            surface.at(&[0.4]).0
        );
    }
}
