//! Maps the default roof over depth and number of bays, sizing every combination. Writes
//! `landscape.json`: a row per number of bays of how much steel each depth takes, in kilograms, with
//! null where a shape can't be built, and how many nodes each number of bays has. Also writes
//! `trusses.json`: where the nodes are, to draw any of the shapes.
//!
//! `cargo run --release -p space-truss --bin landscape -- <output folder>`

use space_truss::{Design, Failure, Formula, Layer, Model, Roof, Truss};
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

    // Steel is truss and purlins, by weight. With the nodes, that's all a cost depends on, so whoever
    // reads this can set the prices.
    let steel: Vec<String> = cells
        .chunks(depths.len())
        .map(|row| {
            let row: Vec<String> = row
                .iter()
                .map(|cell| match cell {
                    Ok(design) => format!("{:.0}", design.steel + design.purlins),
                    Err(_) => "null".to_string(),
                })
                .collect();
            format!("[{}]", row.join(","))
        })
        .collect();
    let nodes: Vec<usize> = cells
        .chunks(depths.len())
        .map(|row| {
            let design = row.iter().flatten().next();
            design.expect("some depth works").truss.nodes.len()
        })
        .collect();
    let json = format!(
        "{{\"depths\":{depths:?},\n\"bays\":{bays:?},\n\"nodes\":{nodes:?},\n\"steel\":[\n{}\n]}}\n",
        steel.join(",\n")
    );
    fs::create_dir_all(&folder).unwrap_or_else(|error| panic!("{folder}: {error}"));
    write(&format!("{folder}/landscape.json"), &json);

    let trusses: Vec<String> = bays.iter().map(|&bays| outline(&model, bays)).collect();
    let json = format!("[\n{}\n]\n", trusses.join(",\n"));
    write(&format!("{folder}/trusses.json"), &json);
}

fn write(path: &str, text: &str) {
    fs::write(path, text).unwrap_or_else(|error| panic!("{path}: {error}"));
    eprintln!("wrote {path}");
}

/// The truss with this many bays, as its nodes and members. Only the lower nodes move with the depth,
/// each along a straight line, so its two ends place it at any depth: `shallow` and `deep` are the
/// nodes at the least and greatest depths, in centimetres, x, y and z in turn.
fn outline(model: &Model, bays: usize) -> String {
    let roof = Roof::default();
    let formula = Formula::parse("a").expect("a formula");
    let truss = |cm: usize| {
        let depth = [cm as f64 / 100.0];
        let truss = Truss::new(
            model.surface(),
            &roof.supports,
            roof.bearing,
            bays,
            &formula,
            &depth,
        );
        truss.expect("enough nodes for the columns")
    };
    let (shallow, deep) = (truss(SHALLOWEST), truss(DEEPEST));
    let places = |truss: &Truss| {
        let all = truss.nodes.iter().flatten();
        let all: Vec<String> = all
            .map(|x| format!("{}", (x * 100.0).round() as i64))
            .collect();
        all.join(",")
    };
    let members = |layer: Layer| {
        let these = shallow
            .members
            .iter()
            .filter(|member| member.layer == layer);
        let ends: Vec<String> = these
            .map(|member| format!("{},{}", member.ends[0], member.ends[1]))
            .collect();
        ends.join(",")
    };
    format!(
        "{{\"shallow\":[{}],\"deep\":[{}],\"top\":[{}],\"bottom\":[{}],\"web\":[{}],\"supports\":{:?}}}",
        places(&shallow),
        places(&deep),
        members(Layer::Top),
        members(Layer::Bottom),
        members(Layer::Web),
        shallow.supports
    )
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
