//! How long the engine takes to suggest a design, as tests, parameters and limits add up.

use next_guess::{Engine, Outcome, Parameter, Search, Space};
use std::time::Instant;

fn main() {
    for (size, limits) in [(2, 0), (4, 0), (6, 0), (4, 5)] {
        let mut engine = Engine::new(Space::new(vec![Parameter::continuous(0.0, 1.0); size]), 1);
        let mut times = Vec::new();
        for _ in 0..60 {
            let started = Instant::now();
            let design = engine.ask().expect("an endless space");
            times.push(started.elapsed().as_secs_f64() * 1000.0);
            let cost: f64 = design
                .iter()
                .enumerate()
                .map(|(k, x)| (5.0 * x + k as f64).sin())
                .sum();
            let uses = (0..limits).map(|k| 0.5 + design[k % size]).collect();
            engine.tell(&design, Outcome::Tested { cost, uses });
        }
        let around = |at: usize| times[at - 4..=at].iter().sum::<f64>() / 5.0;
        println!(
            "{size} parameters, {limits} limits: {:.0} ms after 20 tests, {:.0} ms after 40, {:.0} ms after 60",
            around(19),
            around(39),
            around(59)
        );
    }
}
