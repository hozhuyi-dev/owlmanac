//! The engine: learn the landscape from the tests so far, then test where that's worth most.

use crate::Search;
use crate::landscape::{Estimate, Landscape, Learnt};
use crate::outcome::{Outcome, better};
use crate::random::Rng;
use crate::space::{Space, contains};
use crate::spread::spread;

pub struct Engine {
    space: Space,
    rng: Rng,
    /// Spread-out designs still to be tested before the landscape takes over, last first.
    start: Vec<Vec<f64>>,
    points: Vec<Vec<f64>>,
    outcomes: Vec<Outcome>,
    /// What the tests so far say, worked out when first needed.
    landscape: Option<Landscape>,
    learnt: Learnt,
    /// How many designs in a row were expected to save next to nothing.
    quiet: usize,
}

/// A design expected to save less than this share of the best cost is hardly worth testing...
const WORTHWHILE: f64 = 0.0003;
/// ...and after this many in a row, the search has settled. One alone can be a fluke of the fit.
const QUIET: usize = 5;

impl Engine {
    pub fn new(space: Space, seed: u64) -> Self {
        let count = 2 * space.dimensions() + 1;
        Self::starting_with(space, seed, count)
    }

    /// Chooses how many spread-out designs come first.
    pub fn starting_with(space: Space, seed: u64, count: usize) -> Self {
        let mut rng = Rng::new(seed);
        Self {
            start: spread(&space, count, &mut rng),
            space,
            rng,
            points: Vec::new(),
            outcomes: Vec::new(),
            landscape: None,
            learnt: Learnt::default(),
            quiet: 0,
        }
    }

    /// What it thinks a design is like. None until a test has given a cost.
    pub fn estimate(&mut self, design: &[f64]) -> Option<Estimate> {
        let point = self.space.point(design);
        self.look()?.estimate(&point)
    }

    /// Whether more tests are hardly worth it, the design last asked for included. It can be wrong,
    /// so it only advises: `ask` goes on answering.
    pub fn settled(&self) -> bool {
        self.quiet >= QUIET
    }

    fn look(&mut self) -> Option<&Landscape> {
        if self.landscape.is_none() {
            self.landscape = Landscape::fit(&self.points, &self.outcomes, &mut self.learnt);
        }
        self.landscape.as_ref()
    }

    /// The untested point where a test is worth most: the best of many random points and of points
    /// around the best tests, each then nudged uphill.
    fn most_promising(&mut self) -> Option<Vec<f64>> {
        const ANYWHERE: usize = 1000;
        const NEARBY: usize = 100;
        const CLIMBED: usize = 5;
        self.look()?;
        let landscape = self.landscape.as_ref()?;

        let mut order: Vec<usize> = (0..self.points.len()).collect();
        order.sort_by(|&a, &b| {
            let (a, b) = (&self.outcomes[a], &self.outcomes[b]);
            better(b, a).cmp(&better(a, b))
        });
        let mut points: Vec<Vec<f64>> = (0..ANYWHERE)
            .map(|_| self.space.random_point(&mut self.rng))
            .collect();
        for &at in order.iter().take(3) {
            for _ in 0..NEARBY {
                let near: Vec<f64> = self.points[at]
                    .iter()
                    .map(|x| (x + 0.1 * self.rng.normal()).clamp(0.0, 1.0))
                    .collect();
                points.push(self.space.snap(&near));
            }
        }
        points.retain(|point| !contains(&self.points, point));
        let mut scored: Vec<(f64, Vec<f64>)> = points
            .into_iter()
            .map(|point| (landscape.worth(&point), point))
            .collect();
        scored.sort_by(|a, b| b.0.total_cmp(&a.0));
        scored.truncate(CLIMBED);

        for (best, point) in &mut scored {
            let mut step = 0.1;
            while step > 1e-3 {
                let mut moved = false;
                for axis in 0..point.len() {
                    for way in [step, -step] {
                        let mut next = point.clone();
                        next[axis] = (next[axis] + way).clamp(0.0, 1.0);
                        let next = self.space.snap(&next);
                        let score = landscape.worth(&next);
                        if score > *best && !contains(&self.points, &next) {
                            (*best, *point, moved) = (score, next, true);
                        }
                    }
                }
                if !moved {
                    step /= 2.0;
                }
            }
        }
        let (worth, point) = scored.into_iter().max_by(|a, b| a.0.total_cmp(&b.0))?;
        // A share of nothing means nothing, so near a cost of zero go by how costs vary.
        let size = landscape
            .best()
            .unwrap_or(0.0)
            .abs()
            .max(landscape.spread().unwrap_or(0.0));
        self.quiet = match landscape.gain(worth) {
            Some(gain) if gain < WORTHWHILE * size => self.quiet + 1,
            _ => 0,
        };
        Some(point)
    }
}

impl Search for Engine {
    fn ask(&mut self) -> Option<Vec<f64>> {
        while let Some(point) = self.start.pop() {
            if !contains(&self.points, &point) {
                return Some(self.space.design(&point));
            }
        }
        let point = match self.most_promising() {
            Some(point) => point,
            // Random points keep landing on tested ones: there's little left.
            None => self.space.untested_point(&self.points, &mut self.rng)?,
        };
        Some(self.space.design(&point))
    }

    fn tell(&mut self, design: &[f64], outcome: Outcome) {
        self.points.push(self.space.point(design));
        self.outcomes.push(outcome.checked());
        self.landscape = None;
    }
}
