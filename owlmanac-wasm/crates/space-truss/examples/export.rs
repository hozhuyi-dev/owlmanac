//! Writes sized designs of the default roof, and of it under snow and wind, as JSON, one per line, for `scripts/check_truss.py` to
//! analyse and check again.

use space_truss::{Bearing, Formula, Model, Roof, Steel};

fn main() {
    let sliding = Roof::default();
    let pinned = Roof {
        bearing: Bearing::Pinned,
        ..Roof::default()
    };
    let mut weathered = Roof::default();
    weathered.loads.snow = 0.7;
    weathered.loads.wind_down = 0.6;
    let mut windy = weathered.clone();
    windy.loads.wind_down = 1.2;
    for (roof, formula, bays, values) in [
        (&sliding, "a", 5, vec![3.0]),
        (&sliding, "a", 7, vec![2.65]),
        (&sliding, "a", 13, vec![0.7]),
        (&sliding, "a + b*(1-s)", 10, vec![1.2, 0.8]),
        (&pinned, "a", 9, vec![1.5]),
        (&weathered, "a + b*(1-s)", 8, vec![1.6, 0.8]),
        (&windy, "a", 8, vec![2.4]),
    ] {
        let model = Model::new(
            roof.clone(),
            Formula::parse(formula).expect("a valid formula"),
        );
        let design = model.evaluate(bays, &values).expect("a shape that works");
        let truss = &design.truss;
        let list = |of: &dyn Fn(usize) -> String| {
            let all: Vec<String> = (0..truss.members.len()).map(of).collect();
            format!("[{}]", all.join(","))
        };
        let panels: Vec<_> = truss.panels.iter().map(|panel| panel.corners).collect();
        println!(
            "{{\"name\":\"{:?}, {formula}, {bays} bays, {values:?}\",\"nodes\":{:?},\"held\":{:?},\"panels\":{panels:?},\"members\":{},\"diameter\":{},\"thickness\":{},\"tension\":{},\"compression\":{},\"deflection\":{},\"limit\":{},\"steel\":{},\"loads\":[{},{},{},{},{}],\"fy\":{}}}",
            roof.bearing,
            truss.nodes,
            truss.held,
            list(&|at| format!("{:?}", truss.members[at].ends)),
            list(&|at| design.sections[at].diameter.to_string()),
            list(&|at| design.sections[at].thickness.to_string()),
            list(&|at| design.forces[at].tension.to_string()),
            list(&|at| design.forces[at].compression.to_string()),
            design.deflection,
            design.deflection_limit,
            design.steel,
            roof.loads.permanent,
            roof.loads.maintenance,
            roof.loads.snow,
            roof.loads.wind_up,
            roof.loads.wind_down,
            Steel::S355.yield_strength,
        );
    }
}
