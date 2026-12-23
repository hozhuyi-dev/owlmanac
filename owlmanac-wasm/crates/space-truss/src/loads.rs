//! The roof's loads and how they combine (EN 1990, with its recommended factors).

use crate::geometry::{Point, add, cross, length, scale, sub};
use crate::truss::{Member, Panel, Truss};

/// Characteristic loads, in kN/m².
#[derive(Clone, Copy, Debug)]
pub struct Loads {
    /// Cladding, purlins and services, over the roof's own area. The truss's weight is added to it.
    pub permanent: f64,
    /// On plan.
    pub imposed: f64,
    /// Net wind suction, square to the surface and away from it.
    pub uplift: f64,
}

/// The truss's weight, permanent, imposed and uplift: the order of every set of basic cases.
pub const BASIC: usize = 4;
type Combination = [f64; BASIC];

/// Strength (EN 1990, 6.10): gravity at its worst, and uplift with as little weight as possible to resist it.
pub const STRENGTH: [Combination; 2] = [[1.35, 1.35, 1.5, 0.0], [1.0, 1.0, 0.0, 1.5]];
/// Stiffness: the characteristic loads.
pub const STIFFNESS: [Combination; 2] = [[1.0, 1.0, 1.0, 0.0], [1.0, 1.0, 0.0, 1.0]];

const GRAVITY: f64 = 9.81e-3;

/// The most a member bends under its own weight, in kNm, spanning between its nodes. `mass` is in
/// kilograms per metre. Only the weight square to the member bends it, so a steep one bends less.
pub fn own_moment(mass: f64, member: &Member) -> f64 {
    STRENGTH[0][0] * mass * GRAVITY * member.plan_length * member.length / 8.0
}

/// The panel's area, pointing up off the roof: half the cross product of its diagonals.
fn facing(truss: &Truss, panel: &Panel) -> Point {
    let [a, b, c, d] = panel.corners.map(|at| truss.nodes[at]);
    let area = scale(cross(sub(c, a), sub(d, b)), 0.5);
    scale(area, area[2].signum())
}

/// The roof's own area, in m².
pub fn area(truss: &Truss) -> f64 {
    truss
        .panels
        .iter()
        .map(|panel| length(facing(truss, panel)))
        .sum()
}

/// Loads on each node for permanent, imposed and uplift, shared equally by each panel's corners.
pub fn on_roof(truss: &Truss, loads: Loads) -> [Vec<Point>; BASIC - 1] {
    let mut cases = [(); BASIC - 1].map(|()| vec![[0.0; 3]; truss.nodes.len()]);
    for panel in &truss.panels {
        let area = facing(truss, panel);
        let forces = [
            [0.0, 0.0, -loads.permanent * length(area)],
            [0.0, 0.0, -loads.imposed * area[2]],
            scale(area, loads.uplift),
        ];
        for (case, force) in cases.iter_mut().zip(forces) {
            for at in panel.corners {
                case[at] = add(case[at], scale(force, 0.25));
            }
        }
    }
    cases
}

/// The members' own weight, half to each end. `masses` is in kilograms per metre.
pub fn of_members(truss: &Truss, masses: impl Iterator<Item = f64>) -> Vec<Point> {
    let mut forces = vec![[0.0; 3]; truss.nodes.len()];
    for (member, mass) in truss.members.iter().zip(masses) {
        for at in member.ends {
            forces[at][2] -= mass * member.length * GRAVITY / 2.0;
        }
    }
    forces
}
