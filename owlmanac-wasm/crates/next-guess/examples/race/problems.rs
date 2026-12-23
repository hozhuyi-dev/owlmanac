//! What the methods race on: space-truss's default roof, a welded bracket whose best design sits right
//! at its limits, and two standard test functions, there to show the engine isn't tuned to structures.

use crate::bracket;
use next_guess::{Outcome, Parameter, Space};
use space_truss::{Formula, Model, Roof};

type Test = Box<dyn Fn(&[f64]) -> Outcome + Sync>;

pub struct Problem {
    pub name: &'static str,
    pub space: Space,
    pub test: Test,
    /// The best there is, and how near counts as there. None if it isn't known: then it's the best
    /// anyone finds, and 1% of it.
    pub best: Option<(f64, f64)>,
    /// How many times fewer starts it gets, for a slow one.
    pub fewer: u64,
}

pub fn problems() -> Vec<Problem> {
    let uniform = Model::new(Roof::default(), Formula::parse("a").expect("a formula"));
    let bays = Parameter::whole(4, 16);
    let depth = Parameter::stepped(0.4, 4.0, 0.05);
    let cost = |found: Result<space_truss::Design, _>| {
        found.map_or(Outcome::Failed, |design| Outcome::cost(design.cost))
    };
    vec![
        Problem {
            name: "roof: bays, depth",
            space: Space::new(vec![bays, depth]),
            test: Box::new(move |x| cost(uniform.evaluate(x[0].round() as usize, &x[1..]))),
            best: None,
            fewer: 1,
        },
        Problem {
            name: "roof: bays, depth, extra depth over columns, rise",
            space: Space::new(vec![
                bays,
                depth,
                Parameter::stepped(0.0, 3.0, 0.1),
                Parameter::stepped(0.0, 8.0, 0.25),
            ]),
            test: Box::new(move |x| {
                let mut roof = Roof::default();
                for pin in roof.pins.iter_mut().filter(|pin| pin.height > 0.0) {
                    pin.height = x[3];
                }
                let model = Model::new(roof, Formula::parse("a + b*(1-s)").expect("a formula"));
                cost(model.evaluate(x[0].round() as usize, &x[1..3]))
            }),
            best: None,
            fewer: 2,
        },
        Problem {
            name: "bracket",
            space: bracket::space(),
            test: Box::new(bracket::test),
            best: Some((bracket::BEST, 0.01 * bracket::BEST)),
            fewer: 1,
        },
        Problem {
            name: "Branin",
            space: Space::new(vec![
                Parameter::continuous(-5.0, 10.0),
                Parameter::continuous(0.0, 15.0),
            ]),
            test: Box::new(|x| Outcome::cost(branin(x[0], x[1]))),
            best: Some((0.397_887, 0.1)),
            fewer: 1,
        },
        Problem {
            name: "Hartmann",
            space: Space::new(vec![Parameter::continuous(0.0, 1.0); 6]),
            test: Box::new(|x| Outcome::cost(hartmann(x))),
            best: Some((-3.322_37, 0.2)),
            fewer: 1,
        },
    ]
}

fn branin(x: f64, y: f64) -> f64 {
    use std::f64::consts::PI;
    (y - 5.1 / (4.0 * PI * PI) * x * x + 5.0 / PI * x - 6.0).powi(2)
        + 10.0 * (1.0 - 1.0 / (8.0 * PI)) * x.cos()
        + 10.0
}

fn hartmann(x: &[f64]) -> f64 {
    const ALPHA: [f64; 4] = [1.0, 1.2, 3.0, 3.2];
    const A: [[f64; 6]; 4] = [
        [10.0, 3.0, 17.0, 3.5, 1.7, 8.0],
        [0.05, 10.0, 17.0, 0.1, 8.0, 14.0],
        [3.0, 3.5, 1.7, 10.0, 17.0, 8.0],
        [17.0, 8.0, 0.05, 10.0, 0.1, 14.0],
    ];
    const P: [[f64; 6]; 4] = [
        [0.1312, 0.1696, 0.5569, 0.0124, 0.8283, 0.5886],
        [0.2329, 0.4135, 0.8307, 0.3736, 0.1004, 0.9991],
        [0.2348, 0.1451, 0.3522, 0.2883, 0.3047, 0.6650],
        [0.4047, 0.8828, 0.8732, 0.5743, 0.1091, 0.0381],
    ];
    -(0..4)
        .map(|i| {
            let away: f64 = (0..6).map(|j| A[i][j] * (x[j] - P[i][j]).powi(2)).sum();
            ALPHA[i] * (-away).exp()
        })
        .sum::<f64>()
}
