//! A genetic algorithm: random designs first, then children of the better ones, mixed and nudged. It
//! breeds one child at a time from the best designs so far, which suits few tests better than whole
//! generations.

use crate::outcome::better;
use crate::random::Rng;
use crate::space::{Space, contains};
use crate::{Outcome, Search};

pub struct Genetic {
    space: Space,
    rng: Rng,
    points: Vec<Vec<f64>>,
    outcomes: Vec<Outcome>,
}

/// How many of the best designs breed, and how many random ones come first.
const PARENTS: usize = 8;
/// How far a child is nudged, on the unit cube.
const NUDGE: f64 = 0.1;

impl Genetic {
    pub fn new(space: Space, seed: u64) -> Self {
        Self {
            space,
            rng: Rng::new(seed),
            points: Vec::new(),
            outcomes: Vec::new(),
        }
    }

    /// The better of two of the parents, picked at random.
    fn parent(&mut self, parents: &[usize]) -> Vec<f64> {
        let (a, b) = (self.rng.below(parents.len()), self.rng.below(parents.len()));
        self.points[parents[a.min(b)]].clone()
    }
}

impl Search for Genetic {
    fn ask(&mut self) -> Option<Vec<f64>> {
        const TRIES: usize = 50;
        if self.points.len() >= PARENTS {
            let mut parents: Vec<usize> = (0..self.points.len()).collect();
            parents.sort_by(|&a, &b| {
                let (a, b) = (&self.outcomes[a], &self.outcomes[b]);
                better(b, a).cmp(&better(a, b))
            });
            parents.truncate(PARENTS);
            for _ in 0..TRIES {
                let (mother, father) = (self.parent(&parents), self.parent(&parents));
                let child: Vec<f64> = mother
                    .iter()
                    .zip(&father)
                    .map(|(a, b)| {
                        let mixed = a + self.rng.unit() * (b - a);
                        (mixed + NUDGE * self.rng.normal()).clamp(0.0, 1.0)
                    })
                    .collect();
                let child = self.space.snap(&child);
                if !contains(&self.points, &child) {
                    return Some(self.space.design(&child));
                }
            }
        }
        let point = self.space.untested_point(&self.points, &mut self.rng)?;
        Some(self.space.design(&point))
    }

    fn tell(&mut self, design: &[f64], outcome: Outcome) {
        self.points.push(self.space.point(design));
        self.outcomes.push(outcome.checked());
    }
}
