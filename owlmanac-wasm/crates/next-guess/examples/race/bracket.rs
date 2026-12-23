//! A welded bracket: the classic welded beam problem, in S355 and to Eurocode 3. A flat bar lapped
//! onto a plate, held by a fillet weld along its top and bottom edges, carries a load at its free end.
//! Millimetres and newtons. `scripts/check_bracket.py` works it out separately, and finds its best.

use next_guess::{Outcome, Parameter, Space};
use std::f64::consts::SQRT_2;

/// The cheapest bracket there is, from SciPy.
pub const BEST: f64 = 28.6352;

/// From the end of the welds to the load.
const REACH: f64 = 400.0;
const DESIGN_LOAD: f64 = 30e3;
const SERVICE_LOAD: f64 = 20e3;
const E: f64 = 210e3;
const G: f64 = 81e3;
const YIELD: f64 = 355.0;
const ULTIMATE: f64 = 490.0;
/// Per kilogram, in the ratio of the original problem.
const STEEL_RATE: f64 = 4.0;
const WELD_RATE: f64 = 92.0;
const DENSITY: f64 = 7.85e-6;

/// Weld leg, weld length, bar depth and bar thickness.
pub fn space() -> Space {
    Space::new(vec![
        Parameter::continuous(4.3, 20.0),
        Parameter::continuous(30.0, 300.0),
        Parameter::continuous(40.0, 300.0),
        Parameter::continuous(4.0, 40.0),
    ])
}

pub fn test(design: &[f64]) -> Outcome {
    let &[leg, length, depth, thickness] = design else {
        panic!("a bracket has four parameters");
    };
    let throat = leg / SQRT_2;
    let bar = depth * thickness * (REACH + length);
    let cost = DENSITY * (STEEL_RATE * bar + WELD_RATE * leg * leg * length);
    Outcome::Tested {
        cost,
        uses: vec![
            weld(throat, length, depth),
            bending(depth, thickness),
            // Sag, against a limit of the reach over 200.
            SERVICE_LOAD * REACH.powi(3) / (E * thickness * depth.powi(3) / 4.0) / (REACH / 200.0),
            // The weld has to fit on the bar's edge.
            leg / thickness,
            // EN 1993-1-8, 4.5.1: a shorter weld doesn't count.
            f64::max(30.0, 6.0 * throat) / length,
        ],
    }
}

/// EN 1993-1-8, 4.5.3.3: the most any millimetre of weld carries, at the corners furthest from the
/// middle of the pair, against its strength. The ends of each weld don't count.
fn weld(throat: f64, length: f64, depth: f64) -> f64 {
    let full = (length - 2.0 * throat).max(1e-3);
    let polar = 2.0 * (full.powi(3) / 12.0 + full * (depth / 2.0).powi(2));
    let twist = DESIGN_LOAD * (REACH + length / 2.0) / polar;
    let across = twist * depth / 2.0;
    let down = DESIGN_LOAD / 2.0 / full + twist * full / 2.0;
    let strength = ULTIMATE / (3f64.sqrt() * 0.9 * 1.25);
    across.hypot(down) / (throat * strength)
}

/// EN 1993-1-1, 6.3.2.2: bending, with a deep thin bar free to twist sideways, on curve d.
fn bending(depth: f64, thickness: f64) -> f64 {
    let modulus = thickness * depth.powi(2) / 6.0;
    let minor = depth * thickness.powi(3) / 12.0;
    let critical = 4.013 / REACH * (E * minor * G * 4.0 * minor).sqrt();
    let slenderness = (modulus * YIELD / critical).sqrt();
    let phi = 0.5 * (1.0 + 0.76 * (slenderness - 0.2) + slenderness.powi(2));
    let reduction = if slenderness <= 0.2 {
        1.0
    } else {
        (1.0 / (phi + (phi.powi(2) - slenderness.powi(2)).sqrt())).min(1.0)
    };
    DESIGN_LOAD * REACH / (reduction * modulus * YIELD)
}
