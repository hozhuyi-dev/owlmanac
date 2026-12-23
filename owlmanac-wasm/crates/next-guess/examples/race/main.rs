//! Races the engine against the usual methods: how many tests each needs to get near the best design,
//! over many random starts, and where the engine's own stopping rule would have stopped it.
//!
//! `cargo run --release -p next-guess --example race -- [starts] [part of a problem's name] [file]`
//!
//! With a file, also writes it what a chart of the race needs, as JSON. For one problem at a time.

mod bracket;
mod problems;

use next_guess::{Engine, Genetic, Grid, Outcome, Random, Search, Walk};
use problems::{Problem, problems};
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

const TESTS: usize = 60;
/// "pass/fail" is the engine told only whether a design passes, not how near its limits it is.
const METHODS: [&str; 5] = ["random", "genetic", "walk", "pass/fail", "engine"];

struct Run {
    method: usize,
    /// The cheapest passing design after each test.
    best: Vec<f64>,
    /// How many tests it had done when it settled, if it did.
    settled: Option<usize>,
}

fn main() {
    let mut args = std::env::args().skip(1);
    let starts: u64 = args
        .next()
        .map_or(100, |count| count.parse().expect("a number"));
    let only = args.next().unwrap_or_default();
    let file = args.next();
    for problem in problems()
        .iter()
        .filter(|problem| problem.name.contains(&only))
    {
        race(problem, starts.div_ceil(problem.fewer), file.as_deref());
    }
}

fn race(problem: &Problem, starts: u64, file: Option<&str>) {
    // A design tests the same whoever asks, so it's worked out once.
    let known: Mutex<HashMap<Vec<u64>, Outcome>> = Mutex::new(HashMap::new());
    let test = |design: &[f64]| {
        let key: Vec<u64> = design.iter().map(|x| x.to_bits()).collect();
        if let Some(outcome) = known.lock().unwrap().get(&key) {
            return outcome.clone();
        }
        let outcome = (problem.test)(design);
        known.lock().unwrap().insert(key, outcome.clone());
        outcome
    };
    let limited = matches!((problem.test)(&problem.space.design(&vec![0.5; problem.space.dimensions()])),
        Outcome::Tested { uses, .. } if !uses.is_empty());

    let next = AtomicU64::new(0);
    let done = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    let (seed, method) = (at / METHODS.len() as u64, at as usize % METHODS.len());
                    if seed >= starts {
                        return;
                    }
                    let space = problem.space.clone();
                    let (best, settled) = match METHODS[method] {
                        "random" => run(&mut Random::new(space, seed), &test, |_| false),
                        "genetic" => run(&mut Genetic::new(space, seed), &test, |_| false),
                        "walk" => run(&mut Walk::new(space, seed), &test, |_| false),
                        "pass/fail" if !limited => continue,
                        "pass/fail" => run(
                            &mut Engine::new(space, seed),
                            &|x| test(x).passing().map_or(Outcome::Failed, Outcome::cost),
                            Engine::settled,
                        ),
                        _ => run(&mut Engine::new(space, seed), &test, Engine::settled),
                    };
                    done.lock().unwrap().push(Run {
                        method,
                        best,
                        settled,
                    });
                }
            });
        }
    });
    let runs = done.into_inner().unwrap();
    let grids: Vec<f64> = [10, 20, 40, 60]
        .map(|tests| {
            let (best, _) = run(&mut Grid::new(problem.space.clone(), tests), &test, |_| {
                false
            });
            *best.last().expect("a test")
        })
        .to_vec();

    let found = runs
        .iter()
        .filter_map(|run| run.best.last().copied())
        .fold(f64::INFINITY, f64::min);
    let (best, near) = problem.best.unwrap_or((found, 0.01 * found));
    report(problem, starts, &runs, &grids, best, near);
    if let Some(file) = file {
        let json = chart(starts, &runs, best, near);
        std::fs::write(file, json).unwrap_or_else(|error| panic!("{file}: {error}"));
    }
}

/// For each method, after each test: how far over the best it typically is, as a share (null while a
/// typical search has nothing that passes), and the share of searches that are there.
fn chart(starts: u64, runs: &[Run], best: f64, near: f64) -> String {
    let methods: Vec<String> = METHODS
        .iter()
        .enumerate()
        .filter_map(|(method, name)| {
            let runs: Vec<&Run> = runs.iter().filter(|run| run.method == method).collect();
            if runs.is_empty() {
                return None;
            }
            let after = |test: usize| runs.iter().map(move |run| run.best[test]);
            let over: Vec<String> = (0..TESTS)
                .map(|test| {
                    let typical = quantile(&after(test).collect::<Vec<_>>(), 0.5) / best - 1.0;
                    if typical.is_finite() {
                        format!("{typical:.4}")
                    } else {
                        "null".to_string()
                    }
                })
                .collect();
            let found: Vec<String> = (0..TESTS)
                .map(|test| {
                    let there = after(test).filter(|&cost| cost <= (best + near) * (1.0 + 1e-9));
                    format!("{:.2}", there.count() as f64 / runs.len() as f64)
                })
                .collect();
            Some(format!(
                "\"{name}\":{{\"over\":[{}],\n\"found\":[{}]}}",
                over.join(","),
                found.join(",")
            ))
        })
        .collect();
    format!(
        "{{\"starts\":{starts},\"best\":{best:.4},\n\"methods\":{{\n{}\n}}}}\n",
        methods.join(",\n")
    )
}

/// Runs a search, noting the best passing cost after each test and when it settled.
fn run<S: Search>(
    search: &mut S,
    test: &impl Fn(&[f64]) -> Outcome,
    has_settled: impl Fn(&S) -> bool,
) -> (Vec<f64>, Option<usize>) {
    let (mut best, mut settled) = (Vec::new(), None);
    let mut cheapest = f64::INFINITY;
    while best.len() < TESTS
        && let Some(design) = search.ask()
    {
        if settled.is_none() && has_settled(search) {
            settled = Some(best.len());
        }
        let outcome = test(&design);
        cheapest = cheapest.min(outcome.passing().unwrap_or(f64::INFINITY));
        search.tell(&design, outcome);
        best.push(cheapest);
    }
    (best, settled)
}

fn report(problem: &Problem, starts: u64, runs: &[Run], grids: &[f64], best: f64, near: f64) {
    // How far off, in hundredths of the best cost for structures. The test functions' best is no
    // scale to go by, so theirs are plain differences.
    let relative = near == 0.01 * best;
    let off = |cost: f64| {
        if relative {
            100.0 * (cost / best - 1.0)
        } else {
            cost - best
        }
    };
    let there = off(best + near) * (1.0 + 1e-9);

    println!("\n{}: best {best:.4}, {starts} starts", problem.name);
    println!(
        "            tests to get within {there:.1}   there within        typically off by, after"
    );
    println!("            10%   half   90%        10    20    40    60     10     20     40");
    for (method, name) in METHODS.iter().enumerate() {
        let runs: Vec<Vec<f64>> = runs
            .iter()
            .filter(|run| run.method == method)
            .map(|run| run.best.iter().map(|&cost| off(cost)).collect())
            .collect();
        if runs.is_empty() {
            continue;
        }
        let needed: Vec<f64> = runs
            .iter()
            .map(|run| {
                run.iter()
                    .position(|&off| off <= there)
                    .map_or(f64::INFINITY, |at| at as f64 + 1.0)
            })
            .collect();
        let at = |share: f64| match quantile(&needed, share) {
            tests if tests.is_finite() => tests.to_string(),
            _ => format!(">{TESTS}"),
        };
        let within = |tests: f64| {
            100 * needed.iter().filter(|&&needed| needed <= tests).count() / needed.len()
        };
        let typical = |tests: usize| {
            let bests: Vec<f64> = runs.iter().map(|run| run[tests - 1]).collect();
            quantile(&bests, 0.5)
        };
        println!(
            "{name:10} {:>4} {:>6} {:>5}      {:3}%  {:3}%  {:3}%  {:3}%  {:5.2}  {:5.2}  {:5.2}",
            at(0.1),
            at(0.5),
            at(0.9),
            within(10.0),
            within(20.0),
            within(40.0),
            within(60.0),
            typical(10),
            typical(20),
            typical(40),
        );
    }
    let grids: Vec<String> = grids
        .iter()
        .map(|&cost| format!("{:.2}", off(cost)))
        .collect();
    println!("grid of 10, 20, 40, 60: off by {}", grids.join(", "));

    // Where the engine's own advice would have stopped it.
    let (tests, offs): (Vec<f64>, Vec<f64>) = runs
        .iter()
        .filter(|run| METHODS[run.method] == "engine")
        .map(|run| {
            let tests = run.settled.unwrap_or(run.best.len());
            (tests as f64, off(run.best[tests - 1]))
        })
        .unzip();
    println!(
        "engine settles after {}, {}, {} tests; then off by {:.2}, {:.2}; not there yet in {}%",
        quantile(&tests, 0.1),
        quantile(&tests, 0.5),
        quantile(&tests, 0.9),
        quantile(&offs, 0.5),
        quantile(&offs, 0.9),
        100 * offs.iter().filter(|&&off| off > there).count() / offs.len(),
    );
}

fn quantile(values: &[f64], share: f64) -> f64 {
    let mut values = values.to_vec();
    values.sort_by(f64::total_cmp);
    values[(share * values.len() as f64) as usize]
}
