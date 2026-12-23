//! How far each assumption moves the default roof's best shape. For each, the cheapest bays and
//! depth, and how much of the map costs within 5%, 10% and 25% of it.
//!
//! `cargo run --release -p space-truss --example sensitivity`

use space_truss::{Bearing, Formula, Model, Rates, Roof};

const DEPTHS: usize = 20;

fn main() {
    let roof = Roof::default;
    let cases: Vec<(&str, Roof)> = vec![
        ("default", roof()),
        (
            "no purlins or slenderness limit",
            Roof {
                purlins: 0.0,
                slenderness: f64::INFINITY,
                ..roof()
            },
        ),
        (
            "no purlins",
            Roof {
                purlins: 0.0,
                ..roof()
            },
        ),
        (
            "no slenderness limit",
            Roof {
                slenderness: f64::INFINITY,
                ..roof()
            },
        ),
        (
            "purlins 1.5",
            Roof {
                purlins: 1.5,
                ..roof()
            },
        ),
        (
            "nodes at a third",
            Roof {
                rates: Rates {
                    node: 50.0,
                    ..roof().rates
                },
                ..roof()
            },
        ),
        (
            "nodes at double",
            Roof {
                rates: Rates {
                    node: 300.0,
                    ..roof().rates
                },
                ..roof()
            },
        ),
        (
            "pinned columns",
            Roof {
                bearing: Bearing::Pinned,
                ..roof()
            },
        ),
    ];
    println!("{:32} bays depth  truss  nodes   cost   5%  10%  25%", "");
    std::thread::scope(|scope| {
        let runs: Vec<_> = cases
            .into_iter()
            .map(|(name, roof)| scope.spawn(move || row(name, roof)))
            .collect();
        for run in runs {
            println!("{}", run.join().expect("a row"));
        }
    });
}

fn row(name: &str, roof: Roof) -> String {
    let model = Model::new(roof, Formula::parse("a").expect("a formula"));
    let mut found = Vec::new();
    for bays in 4..=16 {
        for step in 1..=DEPTHS {
            let depth = step as f64 * 0.25;
            if let Ok(design) = model.evaluate(bays, &[depth]) {
                found.push((
                    design.cost,
                    bays,
                    depth,
                    design.steel,
                    design.truss.nodes.len(),
                ));
            }
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (cost, bays, depth, steel, nodes) = found[0];
    let within = |share: f64| {
        let count = found.iter().filter(|one| one.0 <= cost * share).count();
        100.0 * count as f64 / (13 * DEPTHS) as f64
    };
    format!(
        "{name:32} {bays:4} {depth:5.2} {steel:6.0} {nodes:6} {cost:6.0} {:4.0} {:4.0} {:4.0}",
        within(1.05),
        within(1.1),
        within(1.25)
    )
}
