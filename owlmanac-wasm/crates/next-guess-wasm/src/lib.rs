//! next-guess for JavaScript. Each method converts its arguments, calls `next-guess`, and converts the
//! answer; anything more belongs in that crate.

use next_guess::{Genetic, Grid, Outcome, Parameter, Random, Space, Walk};
use wasm_bindgen::prelude::*;

/// A search, one test at a time.
#[wasm_bindgen]
pub struct Search {
    search: Box<dyn next_guess::Search>,
}

#[wasm_bindgen]
impl Search {
    /// `parameters` holds each one's low, high and step in turn, with a step of 0 for any value.
    /// `tests` is only for a grid, which has to know beforehand how fine to be.
    #[wasm_bindgen(constructor)]
    pub fn new(
        method: &str,
        parameters: &[f64],
        seed: u32,
        tests: usize,
    ) -> Result<Search, JsError> {
        let space = space(parameters)?;
        let seed = seed.into();
        let search: Box<dyn next_guess::Search> = match method {
            "grid" => Box::new(Grid::new(space, tests)),
            "random" => Box::new(Random::new(space, seed)),
            "genetic" => Box::new(Genetic::new(space, seed)),
            "walk" => Box::new(Walk::new(space, seed)),
            _ => return Err(JsError::new(&format!("no search is called {method}"))),
        };
        Ok(Search { search })
    }

    /// The next design to test, or `undefined` when there's nothing left to try.
    pub fn ask(&mut self) -> Option<Vec<f64>> {
        self.search.ask()
    }

    /// What testing a design found: its cost, or `undefined` if it failed.
    pub fn tell(&mut self, design: &[f64], cost: Option<f64>) {
        self.search
            .tell(design, cost.map_or(Outcome::Failed, Outcome::cost));
    }
}

fn space(parameters: &[f64]) -> Result<Space, JsError> {
    let (each, rest) = parameters.as_chunks::<3>();
    let sound = |&[low, high, step]: &[f64; 3]| low < high && step >= 0.0 && high.is_finite();
    if each.is_empty() || !rest.is_empty() || !each.iter().all(sound) {
        return Err(JsError::new(
            "each parameter needs a low, a higher high, and a step",
        ));
    }
    let parameter = |&[low, high, step]: &[f64; 3]| Parameter {
        low,
        high,
        step: (step > 0.0).then_some(step),
    };
    Ok(Space::new(each.iter().map(parameter).collect()))
}
