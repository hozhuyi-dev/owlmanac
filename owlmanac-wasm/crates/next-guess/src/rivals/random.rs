//! Random designs, each picked without looking at the last.

use crate::random::Rng;
use crate::space::Space;
use crate::{Outcome, Search};

pub struct Random {
    space: Space,
    rng: Rng,
    points: Vec<Vec<f64>>,
}

impl Random {
    pub fn new(space: Space, seed: u64) -> Self {
        Self {
            space,
            rng: Rng::new(seed),
            points: Vec::new(),
        }
    }
}

impl Search for Random {
    fn ask(&mut self) -> Option<Vec<f64>> {
        let point = self.space.untested_point(&self.points, &mut self.rng)?;
        Some(self.space.design(&point))
    }

    fn tell(&mut self, design: &[f64], _outcome: Outcome) {
        self.points.push(self.space.point(design));
    }
}
