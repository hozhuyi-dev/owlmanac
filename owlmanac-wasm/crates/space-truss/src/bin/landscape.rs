//! Maps what the default roof costs over depth and number of bays, sizing every combination. Writes
//! `landscape.json`: a row of costs per number of bays, with null where a shape can't be built.
//!
//! `cargo run --release -p space-truss --bin landscape -- <output folder>`

use space_truss::{Design, Failure, Formula, Model, Roof};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;
use std::{env, fs, process};

const BAYS: std::ops::RangeInclusive<usize> = 4..=16;
/// Depths, in centimetres.
const SHALLOWEST: usize = 40;
const DEEPEST: usize = 400;
const STEP: usize = 5;

type Cell = Result<Design, Failure>;

fn main() {
    let Some(folder) = env::args().nth(1) else {
        eprintln!("usage: landscape <output folder>");
        process::exit(1);
    };
    let model = Model::new(Roof::default(), Formula::parse("a").expect("a formula"));
    let depths: Vec<f64> = (SHALLOWEST..=DEEPEST)
        .step_by(STEP)
        .map(|cm| cm as f64 / 100.0)
        .collect();
    let bays: Vec<usize> = BAYS.collect();

    let started = Instant::now();
    let cells = map(&model, &bays, &depths);
    let analyses: usize = cells.iter().flatten().map(|design| design.analyses).sum();
    eprintln!(
        "{} shapes, {analyses} analyses, {:.1} s",
        cells.len(),
        started.elapsed().as_secs_f64()
    );

    let list = |of: &dyn Fn(&Design) -> f64| {
        let rows: Vec<String> = cells
            .chunks(depths.len())
            .map(|row| {
                let row: Vec<String> = row
                    .iter()
                    .map(|cell| match cell {
                        Ok(design) => format!("{:.0}", of(design)),
                        Err(_) => "null".to_string(),
                    })
                    .collect();
                format!("[{}]", row.join(","))
            })
            .collect();
        format!("[\n{}\n]", rows.join(",\n"))
    };
    let json = format!(
        "{{\"depths\":{depths:?},\n\"bays\":{bays:?},\n\"cost\":{},\n\"steel\":{},\n\"nodes\":{}}}\n",
        list(&|design| design.cost),
        list(&|design| design.steel),
        list(&|design| design.truss.nodes.len() as f64),
    );
    fs::create_dir_all(&folder).unwrap_or_else(|error| panic!("{folder}: {error}"));
    let path = format!("{folder}/landscape.json");
    fs::write(&path, json).unwrap_or_else(|error| panic!("{path}: {error}"));
    eprintln!("wrote {path}");
}

fn map(model: &Model, bays: &[usize], depths: &[f64]) -> Vec<Cell> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&bays) = bays.get(at / depths.len()) else {
                        return;
                    };
                    let cell = model.evaluate(bays, &[depths[at % depths.len()]]);
                    done.lock().unwrap().push((at, cell));
                }
            });
        }
    });
    let mut cells = done.into_inner().unwrap();
    cells.sort_by_key(|(at, _)| *at);
    cells.into_iter().map(|(_, cell)| cell).collect()
}
