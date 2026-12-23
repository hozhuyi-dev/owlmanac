//! The first few designs, before there's anything to learn from: spread out, so each says something new.

use crate::random::Rng;
use crate::space::{Space, contains};

/// Latin hypercube designs: along each parameter alone they're evenly spaced. Of many, the one whose
/// closest two points are furthest apart.
pub fn spread(space: &Space, count: usize, rng: &mut Rng) -> Vec<Vec<f64>> {
    const TRIES: usize = 60;
    let sets = (0..TRIES).map(|_| latin_hypercube(space, count, rng));
    let mut best = sets
        .map(|set| (closest(&set), set))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .expect("at least one try")
        .1;
    // Coarse steps can put two in the same place.
    let mut distinct: Vec<Vec<f64>> = Vec::new();
    best.retain(|point| {
        let new = !contains(&distinct, point);
        if new {
            distinct.push(point.clone());
        }
        new
    });
    best
}

fn latin_hypercube(space: &Space, count: usize, rng: &mut Rng) -> Vec<Vec<f64>> {
    let columns: Vec<Vec<f64>> = (0..space.dimensions())
        .map(|_| {
            let mut slots: Vec<f64> = (0..count)
                .map(|slot| (slot as f64 + rng.unit()) / count as f64)
                .collect();
            rng.shuffle(&mut slots);
            slots
        })
        .collect();
    (0..count)
        .map(|at| space.snap(&columns.iter().map(|column| column[at]).collect::<Vec<_>>()))
        .collect()
}

fn closest(points: &[Vec<f64>]) -> f64 {
    let mut closest = f64::INFINITY;
    for (at, a) in points.iter().enumerate() {
        for b in &points[..at] {
            let apart = a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum();
            closest = closest.min(apart);
        }
    }
    closest
}
