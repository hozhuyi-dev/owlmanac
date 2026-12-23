//! Laying the truss out under the surface: a square grid on it, a second square grid below, offset
//! by half a bay, and four webs from each lower node up to the corners of its bay.

use crate::formula::{Formula, Place};
use crate::geometry::{Point, length, plan_distance, sub};
use crate::sizing::Failure;
use crate::surface::Surface;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Top,
    Bottom,
    Web,
}

#[derive(Clone, Copy, Debug)]
pub struct Member {
    pub ends: [usize; 2],
    pub layer: Layer,
    pub length: f64,
    /// Its length seen from above.
    pub plan_length: f64,
}

/// What the columns' heads resist, besides moving up or down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bearing {
    /// Free to slide, but for the least that stops the roof drifting or turning.
    Sliding,
    /// Held every way, so an arched roof can push outwards on its columns.
    Pinned,
}

#[derive(Clone, Debug)]
pub struct Truss {
    pub nodes: Vec<Point>,
    pub members: Vec<Member>,
    /// Which ways each node is held: x, y and z.
    pub held: Vec<[bool; 3]>,
    /// The node on each support, in the order the supports were given.
    pub supports: Vec<usize>,
    /// The roof's panels, for sharing out the loads.
    pub panels: Vec<Panel>,
}

#[derive(Clone, Copy, Debug)]
pub struct Panel {
    /// The nodes at its corners, in order around it.
    pub corners: [usize; 4],
}

/// Depths outside these, in metres, are pulled back to them, whatever the formula says.
const DEPTHS: (f64, f64) = (0.2, 20.0);

impl Truss {
    /// `bays` counts along the roof's longer side; the other side gets as many as keep bays square.
    /// Fails when there are more supports than lower nodes to put on them, or the formula gives no depth.
    pub fn new(
        surface: &Surface,
        supports: &[[f64; 2]],
        bearing: Bearing,
        bays: usize,
        depth: &Formula,
        values: &[f64],
    ) -> Result<Self, Failure> {
        let [along, across] = bays_each_way(surface, bays);
        if supports.len() > along * across {
            return Err(Failure::TooFewNodes);
        }
        let columns: Vec<Point> = supports.iter().map(|&[u, v]| surface.at(u, v)).collect();
        let reach = furthest(surface, &columns);

        // Lower nodes sit under the middle of each bay, but the nearest to each support moves onto it.
        let mut places: Vec<[f64; 2]> = (0..along * across)
            .map(|at| {
                [
                    ((at / across) as f64 + 0.5) / along as f64,
                    ((at % across) as f64 + 0.5) / across as f64,
                ]
            })
            .collect();
        let mut taken: Vec<usize> = Vec::new();
        for (support, column) in supports.iter().zip(&columns) {
            let nearest = (0..places.len())
                .filter(|at| !taken.contains(at))
                .min_by(|&a, &b| {
                    let away = |at: usize| {
                        let [u, v] = places[at];
                        plan_distance(surface.at(u, v), *column)
                    };
                    away(a).total_cmp(&away(b))
                })
                .ok_or(Failure::TooFewNodes)?;
            places[nearest] = *support;
            taken.push(nearest);
        }

        // Numbered line by line along the roof, upper then lower, which keeps the stiffness matrix's
        // band as narrow as one bay.
        let line = 2 * across + 1;
        let top = |i: usize, j: usize| i * line + j;
        let bottom = |i: usize, j: usize| i * line + across + 1 + j;
        let mut nodes = Vec::with_capacity((along + 1) * line);
        let mut panels = Vec::with_capacity(along * across);
        for i in 0..=along {
            for j in 0..=across {
                nodes.push(surface.at(i as f64 / along as f64, j as f64 / across as f64));
            }
            for j in (0..across).filter(|_| i < along) {
                let [u, v] = places[i * across + j];
                let s = nearest_distance(surface.at(u, v), &columns) / reach;
                let depth = depth.at(Place { u, v, s }, values);
                if depth.is_nan() {
                    return Err(Failure::NoDepth);
                }
                nodes.push(surface.below(u, v, depth.clamp(DEPTHS.0, DEPTHS.1)));
                panels.push(Panel {
                    corners: [top(i, j), top(i + 1, j), top(i + 1, j + 1), top(i, j + 1)],
                });
            }
        }

        let mut members = Vec::new();
        let mut join = |a: usize, b: usize, layer: Layer| {
            members.push(Member {
                ends: [a, b],
                layer,
                length: length(sub(nodes[a], nodes[b])),
                plan_length: plan_distance(nodes[a], nodes[b]),
            });
        };
        for i in 0..=along {
            for j in 0..=across {
                if i < along {
                    join(top(i, j), top(i + 1, j), Layer::Top);
                }
                if j < across {
                    join(top(i, j), top(i, j + 1), Layer::Top);
                }
                if i < along && j < across {
                    for (corner_i, corner_j) in [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)] {
                        join(bottom(i, j), top(corner_i, corner_j), Layer::Web);
                    }
                    if i + 1 < along {
                        join(bottom(i, j), bottom(i + 1, j), Layer::Bottom);
                    }
                    if j + 1 < across {
                        join(bottom(i, j), bottom(i, j + 1), Layer::Bottom);
                    }
                }
            }
        }

        let supports: Vec<usize> = taken
            .iter()
            .map(|at| bottom(at / across, at % across))
            .collect();
        let held = held(&nodes, &supports, bearing);
        Ok(Self {
            nodes,
            members,
            held,
            supports,
            panels,
        })
    }
}

fn bays_each_way(surface: &Surface, bays: usize) -> [usize; 2] {
    let [along, across] = surface.outline().sides();
    let other = |ratio: f64| ((bays as f64 * ratio).round() as usize).max(1);
    if along >= across {
        [bays, other(across / along)]
    } else {
        [other(along / across), bays]
    }
}

fn nearest_distance(from: Point, columns: &[Point]) -> f64 {
    columns
        .iter()
        .map(|&column| plan_distance(from, column))
        .fold(f64::INFINITY, f64::min)
}

/// How far the roof's remotest point is from a support, on plan.
pub fn furthest(surface: &Surface, columns: &[Point]) -> f64 {
    const STEPS: usize = 40;
    (0..=STEPS * (STEPS + 2))
        .map(|at| {
            let (i, j) = (at / (STEPS + 1), at % (STEPS + 1));
            let point = surface.at(i as f64 / STEPS as f64, j as f64 / STEPS as f64);
            nearest_distance(point, columns)
        })
        .fold(0.0, f64::max)
}

fn held(nodes: &[Point], supports: &[usize], bearing: Bearing) -> Vec<[bool; 3]> {
    let mut held = vec![[false; 3]; nodes.len()];
    for &at in supports {
        held[at] = match bearing {
            Bearing::Sliding => [false, false, true],
            Bearing::Pinned => [true; 3],
        };
    }
    if let (Bearing::Sliding, Some(&first)) = (bearing, supports.first()) {
        held[first] = [true; 3];
        // One more, on the support furthest away and square to the line between them, stops it turning.
        let away = |at: usize| plan_distance(nodes[at], nodes[first]);
        let last = supports
            .iter()
            .copied()
            .max_by(|&a, &b| away(a).total_cmp(&away(b)))
            .expect("there is a first support");
        let line = sub(nodes[last], nodes[first]);
        held[last][usize::from(line[0].abs() >= line[1].abs())] = true;
    }
    held
}
