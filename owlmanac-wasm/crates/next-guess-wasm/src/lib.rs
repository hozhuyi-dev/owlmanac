//! next-guess for JavaScript. Each method converts its arguments, calls `next-guess`, and converts the
//! answer; anything more belongs in that crate.

use next_guess::{
    Expectation, Genetic, Grid, Outcome, Parameter, Random, Search as _, Space, Walk,
};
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

/// The engine: which design to test next, and its picture of the landscape, from tests anywhere the
/// caller likes.
#[wasm_bindgen]
pub struct Engine {
    engine: next_guess::Engine,
    dimensions: usize,
}

#[wasm_bindgen]
impl Engine {
    /// `parameters` as for `Search`. The first `start` designs it asks for are spread out.
    #[wasm_bindgen(constructor)]
    pub fn new(parameters: &[f64], seed: u32, start: usize) -> Result<Engine, JsError> {
        let space = space(parameters)?;
        Ok(Engine {
            dimensions: space.dimensions(),
            engine: next_guess::Engine::starting_with(space, seed.into(), start),
        })
    }

    pub fn ask(&mut self) -> Option<Vec<f64>> {
        self.engine.ask()
    }

    /// `uses` is how much of each limit the design uses, 1 being all of it; always as many of them.
    pub fn tell(&mut self, design: &[f64], cost: Option<f64>, uses: Option<Vec<f64>>) {
        let outcome = cost.map_or(Outcome::Failed, |cost| Outcome::Tested {
            cost,
            uses: uses.unwrap_or_default(),
        });
        self.engine.tell(design, outcome);
    }

    /// Whether more tests are hardly worth it, the design last asked for included.
    pub fn settled(&self) -> bool {
        self.engine.settled()
    }

    /// What it thinks of each design (their values one design after another): five numbers each, the
    /// cost, the low and high it's 95% sure to be between, the chance it can be built within every
    /// limit, and what a test there is expected to save (NaN until a design has passed). Empty until a
    /// test has given a cost.
    pub fn estimates(&mut self, designs: &[f64]) -> Vec<f64> {
        designs
            .chunks_exact(self.dimensions)
            .filter_map(|design| self.engine.estimate(design))
            .flat_map(|guess| {
                let gain = guess.gain.unwrap_or(f64::NAN);
                [guess.cost, guess.low, guess.high, guess.passes, gain]
            })
            .collect()
    }
}

/// Random curves along one parameter, from 0 to 1, that meet the tests: `count` of them, `asked.len()`
/// heights each, one curve after another.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn curves(
    mean: f64,
    spread: f64,
    length: f64,
    tests: &[f64],
    values: &[f64],
    asked: &[f64],
    count: usize,
    seed: u32,
) -> Result<Vec<f64>, JsError> {
    let expected = Expectation {
        mean,
        spread,
        lengths: vec![length],
    };
    let points = |along: &[f64]| along.iter().map(|&x| vec![x]).collect::<Vec<_>>();
    next_guess::curves(
        &expected,
        &points(tests),
        values,
        &points(asked),
        count,
        seed.into(),
    )
    .map(|curves| curves.concat())
    .ok_or_else(|| JsError::new("two tests are in the same place"))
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
