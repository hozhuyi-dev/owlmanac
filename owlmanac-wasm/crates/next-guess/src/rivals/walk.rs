//! What an engineer does by hand: change one parameter at a time, keep what helps, and take smaller
//! steps when nothing does. Out of steps, it starts again somewhere else.

use crate::outcome::better;
use crate::random::Rng;
use crate::space::{Space, contains};
use crate::{Outcome, Search};

pub struct Walk {
    space: Space,
    rng: Rng,
    points: Vec<Vec<f64>>,
    /// Where it stands, and what testing there found. None before the first test of a walk.
    here: Option<(Vec<f64>, Outcome)>,
    step: f64,
    /// The next move: even is up and odd is down, on parameter `turn / 2`.
    turn: usize,
    /// Moves tried since the last that helped.
    fruitless: usize,
}

const FIRST_STEP: f64 = 0.25;
const LAST_STEP: f64 = 0.01;

impl Walk {
    pub fn new(space: Space, seed: u64) -> Self {
        Self {
            space,
            rng: Rng::new(seed),
            points: Vec::new(),
            here: None,
            step: FIRST_STEP,
            turn: 0,
            fruitless: 0,
        }
    }
}

impl Search for Walk {
    fn ask(&mut self) -> Option<Vec<f64>> {
        let moves = 2 * self.space.dimensions();
        while let Some((here, _)) = &self.here {
            if self.fruitless >= moves {
                self.fruitless = 0;
                self.step /= 2.0;
                if self.step < LAST_STEP {
                    self.here = None;
                    break;
                }
            }
            let mut next = here.clone();
            let way = if self.turn.is_multiple_of(2) {
                self.step
            } else {
                -self.step
            };
            next[self.turn / 2] = (next[self.turn / 2] + way).clamp(0.0, 1.0);
            let next = self.space.snap(&next);
            if !contains(&self.points, &next) {
                return Some(self.space.design(&next));
            }
            self.fruitless += 1;
            self.turn = (self.turn + 1) % moves;
        }
        self.step = FIRST_STEP;
        let point = self.space.untested_point(&self.points, &mut self.rng)?;
        Some(self.space.design(&point))
    }

    fn tell(&mut self, design: &[f64], outcome: Outcome) {
        let point = self.space.point(design);
        self.points.push(point.clone());
        let outcome = outcome.checked();
        match &self.here {
            // It helped: stand there, and try the same way again.
            Some((_, best)) if better(&outcome, best) => {
                self.here = Some((point, outcome));
                self.fruitless = 0;
            }
            Some(_) => {
                self.fruitless += 1;
                self.turn = (self.turn + 1) % (2 * self.space.dimensions());
            }
            None => self.here = Some((point, outcome)),
        }
    }
}
