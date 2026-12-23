//! Whole searches, on functions whose best is known.

use next_guess::{Engine, Genetic, Grid, Outcome, Parameter, Random, Search, Space, Walk};

fn bowl(x: &[f64]) -> f64 {
    (x[0] - 7.0).powi(2) + 20.0 * (x[1] - 0.3).powi(2) + 5.0
}

fn space() -> Space {
    Space::new(vec![
        Parameter::whole(0, 20),
        Parameter::continuous(0.0, 1.0),
    ])
}

fn run(
    search: &mut dyn Search,
    tests: usize,
    cost: impl Fn(&[f64]) -> Option<f64>,
) -> Vec<(Vec<f64>, Option<f64>)> {
    let mut done = Vec::new();
    while done.len() < tests
        && let Some(design) = search.ask()
    {
        let cost = cost(&design);
        search.tell(&design, cost.map_or(Outcome::Failed, Outcome::cost));
        done.push((design, cost));
    }
    done
}

fn best(done: &[(Vec<f64>, Option<f64>)]) -> f64 {
    done.iter()
        .filter_map(|(_, cost)| *cost)
        .fold(f64::INFINITY, f64::min)
}

#[test]
fn the_engine_finds_the_bottom_of_a_bowl_from_any_start() {
    for seed in 0..10 {
        let done = run(&mut Engine::new(space(), seed), 18, |x| Some(bowl(x)));
        assert!(best(&done) < 5.05, "seed {seed}: {}", best(&done));
    }
}

#[test]
fn the_engine_steers_away_from_designs_that_fail() {
    // Everything past 7 fails, right beside the best.
    let cost = |x: &[f64]| (x[0] <= 7.0).then(|| bowl(x));
    for seed in 0..5 {
        let done = run(&mut Engine::new(space(), seed), 25, cost);
        assert!(best(&done) < 5.05, "seed {seed}: {}", best(&done));
        assert!(done.iter().filter(|(_, cost)| cost.is_none()).count() < 15);
    }
}

#[test]
fn the_engine_keeps_going_when_everything_fails() {
    assert_eq!(run(&mut Engine::new(space(), 1), 12, |_| None).len(), 12);
    assert_eq!(
        run(&mut Engine::new(space(), 1), 12, |_| Some(f64::NAN)).len(),
        12
    );
    assert_eq!(
        run(&mut Engine::new(space(), 1), 12, |_| Some(3.0)).len(),
        12
    );
}

#[test]
fn the_engine_is_surest_where_it_has_tested() {
    let mut engine = Engine::new(space(), 3);
    assert!(
        engine.estimate(&[7.0, 0.3]).is_none(),
        "nothing to go on yet"
    );
    let done = run(&mut engine, 12, |x| Some(bowl(x)));
    for (design, cost) in &done {
        let estimate = engine.estimate(design).unwrap();
        assert!(estimate.low <= estimate.cost && estimate.cost <= estimate.high);
        let (cost, slack) = (cost.unwrap(), 0.05 * (cost.unwrap() + 1.0));
        assert!(
            (estimate.cost - cost).abs() < slack,
            "{estimate:?} at {cost}"
        );
    }
}

#[test]
fn no_search_repeats_a_test_and_each_seed_repeats_itself() {
    let small = || Space::new(vec![Parameter::whole(1, 5), Parameter::whole(1, 5)]);
    let searches = |seed| -> [Box<dyn Search>; 5] {
        [
            Box::new(Engine::new(small(), seed)),
            Box::new(Random::new(small(), seed)),
            Box::new(Genetic::new(small(), seed)),
            Box::new(Walk::new(small(), seed)),
            Box::new(Grid::new(small(), 25)),
        ]
    };
    for (mut search, mut again) in searches(4).into_iter().zip(searches(4)) {
        // There are 25 designs: it tests each once, then says it's done.
        let done = run(search.as_mut(), 100, |x| Some(x[0] - x[1]));
        assert_eq!(done, run(again.as_mut(), 100, |x| Some(x[0] - x[1])));
        assert_eq!(done.len(), 25);
        let mut designs: Vec<String> = done.iter().map(|(x, _)| format!("{x:?}")).collect();
        designs.sort();
        designs.dedup();
        assert_eq!(designs.len(), 25);
    }
}

/// The bowl, but only designs with x + 10 y of at least 12 pass. The best sits on that line: along it
/// the cost is (x - 7)² + 20 (0.9 - x / 10)² + 5, least at x = 7.33, so at 7 with whole numbers, y = 0.5.
#[test]
fn the_engine_finds_a_best_design_right_at_its_limit() {
    for seed in 0..10 {
        let mut engine = Engine::new(space(), seed);
        let mut best = f64::INFINITY;
        for _ in 0..20 {
            let x = engine.ask().unwrap();
            let outcome = Outcome::Tested {
                cost: bowl(&x),
                uses: vec![12.0 / (x[0] + 10.0 * x[1]).max(0.1)],
            };
            best = best.min(outcome.passing().unwrap_or(f64::INFINITY));
            engine.tell(&x, outcome);
        }
        assert!((5.8 - 1e-6..5.85).contains(&best), "seed {seed}: {best}");
    }
}

#[test]
fn the_engine_says_when_it_has_settled() {
    let mut engine = Engine::new(space(), 2);
    let mut best = f64::INFINITY;
    let mut tests = 0;
    loop {
        let design = engine.ask().unwrap();
        if engine.settled() {
            break;
        }
        best = best.min(bowl(&design));
        engine.tell(&design, Outcome::cost(bowl(&design)));
        tests += 1;
        assert!(tests < 40, "it never settled");
    }
    assert!(tests > 5 && best < 5.01, "{best} after {tests}");
}
