//! An even grid, as fine as the number of tests allows. That number has to be settled beforehand.

use crate::space::{Space, contains};
use crate::{Outcome, Search};

pub struct Grid {
    space: Space,
    /// Still to be tested, last first.
    points: Vec<Vec<f64>>,
}

impl Grid {
    pub fn new(space: Space, tests: usize) -> Self {
        // Grow the shortest side while the whole grid still fits.
        let mut sides = vec![1usize; space.dimensions()];
        while let Some(next) = (0..sides.len())
            .filter(|&at| sides.iter().product::<usize>() / sides[at] * (sides[at] + 1) <= tests)
            .min_by_key(|&at| sides[at])
        {
            sides[next] += 1;
        }
        let mut points: Vec<Vec<f64>> = Vec::new();
        for at in 0..sides.iter().product() {
            let mut rest = at;
            let point: Vec<f64> = sides
                .iter()
                .map(|&side| {
                    let place = rest % side;
                    rest /= side;
                    (place as f64 + 0.5) / side as f64
                })
                .collect();
            let point = space.snap(&point);
            if !contains(&points, &point) {
                points.push(point);
            }
        }
        points.reverse();
        Self { space, points }
    }
}

impl Search for Grid {
    fn ask(&mut self) -> Option<Vec<f64>> {
        self.points.pop().map(|point| self.space.design(&point))
    }

    fn tell(&mut self, _design: &[f64], _outcome: Outcome) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Parameter;

    #[test]
    fn fills_the_space_without_going_over() {
        let space = Space::new(vec![Parameter::continuous(0.0, 1.0); 2]);
        let mut grid = Grid::new(space, 20);
        assert_eq!(grid.points.len(), 20);
        assert_eq!(grid.ask(), Some(vec![0.1, 0.125]));
    }
}
