//! What the tests so far say about everywhere else: a surface for the cost, one for how much of each
//! limit is used, and one for whether a design can be worked out at all.

use crate::gaussian::{Gaussian, Settings};
use crate::improvement::{Guess, log_chance_below, log_expected_improvement};
use crate::outcome::Outcome;
use crate::scale::Scale;

pub struct Landscape {
    /// None until some test has a cost.
    cost: Option<(Gaussian, Scale)>,
    /// The cheapest design that passes, or None if none has yet.
    best: Option<f64>,
    /// The logarithm of how much of each limit is used, so 0 is the limit itself.
    limits: Vec<Gaussian>,
    /// -1 where a design could be worked out and 1 where it failed. None if none ever failed.
    failure: Option<Gaussian>,
}

/// What a design is thought to be like.
#[derive(Clone, Copy, Debug)]
pub struct Estimate {
    pub cost: f64,
    /// About 95% sure to be between these.
    pub low: f64,
    pub high: f64,
    /// The chance that it keeps to every limit.
    pub passes: f64,
    /// How much a test here is expected to improve on the best so far, in units of cost. None until
    /// a design has passed.
    pub gain: Option<f64>,
}

/// What each surface learnt last time, a good place to start looking.
#[derive(Clone, Debug, Default)]
pub struct Learnt {
    cost: Option<Settings>,
    limits: Vec<Settings>,
    failure: Option<Settings>,
}

/// Uses beyond these are pulled back to them: well inside a limit, or far outside it, how far says
/// little about where the limit is.
const USES: (f64, f64) = (0.05, 20.0);

impl Landscape {
    /// Fits every surface. None until there's a test.
    pub fn fit(points: &[Vec<f64>], outcomes: &[Outcome], learnt: &mut Learnt) -> Option<Self> {
        let mut places = Vec::new();
        let mut costs = Vec::new();
        let mut uses: Vec<&[f64]> = Vec::new();
        for (point, outcome) in points.iter().zip(outcomes) {
            if let Outcome::Tested { cost, uses: used } = outcome {
                places.push(point.clone());
                costs.push(*cost);
                uses.push(used);
            }
        }

        let cost = Scale::new(costs.iter().copied()).and_then(|scale| {
            let heights: Vec<f64> = costs.iter().map(|&cost| scale.to(cost)).collect();
            let surface = Gaussian::fit(&places, &heights, learnt.cost.as_ref())?;
            learnt.cost = Some(surface.settings().clone());
            Some((surface, scale))
        });

        let limits: Vec<Gaussian> = (0..uses.first().map_or(0, |used| used.len()))
            .filter_map(|limit| {
                let heights: Vec<f64> = uses
                    .iter()
                    .map(|used| used[limit].clamp(USES.0, USES.1).ln())
                    .collect();
                Gaussian::fit(&places, &heights, learnt.limits.get(limit))
            })
            .collect();
        learnt.limits = limits
            .iter()
            .map(|surface| surface.settings().clone())
            .collect();

        let failed: Vec<f64> = outcomes
            .iter()
            .map(|outcome| {
                if *outcome == Outcome::Failed {
                    1.0
                } else {
                    -1.0
                }
            })
            .collect();
        let failure = if failed.contains(&1.0) {
            Gaussian::fit(points, &failed, learnt.failure.as_ref())
        } else {
            None
        };
        learnt.failure = failure.as_ref().map(|surface| surface.settings().clone());

        (!points.is_empty()).then(|| Self {
            cost,
            best: outcomes
                .iter()
                .filter_map(Outcome::passing)
                .reduce(f64::min),
            limits,
            failure,
        })
    }

    pub fn best(&self) -> Option<f64> {
        self.best
    }

    /// What a test is worth there, as a logarithm: the expected improvement times the chance of
    /// passing. Until a design has passed there's nothing to improve on, so it's that chance alone.
    pub fn worth(&self, point: &[f64]) -> f64 {
        let gain = match (&self.cost, self.best) {
            (Some((surface, scale)), Some(best)) => {
                log_expected_improvement(scale.to(best), surface.at(point))
            }
            _ => 0.0,
        };
        gain + self.log_passes(point)
    }

    /// A difference of `worth` near the best design, in units of cost.
    pub fn gain(&self, worth: f64) -> Option<f64> {
        let ((_, scale), best) = (self.cost.as_ref()?, self.best?);
        Some(best - scale.from(scale.to(best) - worth.exp()))
    }

    /// How far apart typical costs are.
    pub fn spread(&self) -> Option<f64> {
        self.cost.as_ref().map(|(_, scale)| scale.unit())
    }

    fn log_passes(&self, point: &[f64]) -> f64 {
        self.limits
            .iter()
            .chain(&self.failure)
            .map(|surface| log_chance_below(0.0, surface.at(point)))
            .sum()
    }

    pub fn estimate(&self, point: &[f64]) -> Option<Estimate> {
        let (surface, scale) = self.cost.as_ref()?;
        let (height, doubt): Guess = surface.at(point);
        Some(Estimate {
            cost: scale.from(height),
            low: scale.from(height - 1.96 * doubt),
            high: scale.from(height + 1.96 * doubt),
            passes: self.log_passes(point).exp(),
            gain: self.gain(self.worth(point)),
        })
    }
}
