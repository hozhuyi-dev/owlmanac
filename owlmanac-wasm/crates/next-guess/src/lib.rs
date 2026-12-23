//! Finding the best design in few tests. The engine never calls a solver: `ask` names the next design
//! to test, and `tell` records what that found. It knows only of parameters, designs, costs and limits. Start
//! reading at `engine.rs`.

#![forbid(unsafe_code)]

mod cholesky;
mod curves;
mod engine;
mod gaussian;
mod improvement;
mod landscape;
mod minimise;
mod outcome;
mod random;
mod rivals;
mod scale;
mod space;
mod spread;

pub use curves::{Expectation, curves};
pub use engine::Engine;
pub use gaussian::{Gaussian, Settings};
pub use landscape::Estimate;
pub use outcome::Outcome;
pub use random::Rng;
pub use rivals::{genetic::Genetic, grid::Grid, random::Random, walk::Walk};
pub use space::{Parameter, Space};

/// A way of searching, one test at a time.
pub trait Search {
    /// The next design to test, or None when there's nothing left to try.
    fn ask(&mut self) -> Option<Vec<f64>>;

    /// What testing a design found.
    fn tell(&mut self, design: &[f64], outcome: Outcome);
}
