//! Writes sized designs of the default roof as JSON, one per line, for `scripts/check_truss.py` to
//! analyse and check again.

use space_truss::{Bearing, Formula, Model, Roof, Steel};

fn main() {
    let sliding = Roof::default();
    let pinned = Roof {
        bearing: Bearing::Pinned,
        ..Roof::default()
    };
    for (roof, formula, bays, values) in [
        (&sliding, "a", 5, vec![3.0]),
        (&sliding, "a", 7, vec![2.65]),
        (&sliding, "a", 13, vec![0.7]),
        (&sliding, "a + b*(1-s)", 10, vec![1.2, 0.8]),
        (&pinned, "a", 9, vec![1.5]),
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
            "{{\"name\":\"{:?}, {formula}, {bays} bays, {values:?}\",\"nodes\":{:?},\"held\":{:?},\"panels\":{panels:?},\"members\":{},\"diameter\":{},\"thickness\":{},\"tension\":{},\"compression\":{},\"deflection\":{},\"limit\":{},\"steel\":{},\"loads\":[{},{},{}],\"fy\":{}}}",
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
            roof.loads.imposed,
            roof.loads.uplift,
            Steel::S355.yield_strength,
        );
    }
}
