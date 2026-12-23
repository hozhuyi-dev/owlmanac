//! The roof's surface. Four curved edges set its plan (a Coons patch between them), and a cubic
//! B-spline fitted through the pins sets its height. Places on it are named by `u` and `v`, 0 to 1.

use crate::geometry::{Point, add, cross, length, scale, sub};
use crate::matrix::Banded;

/// An edge on plan: a cubic Bézier curve between two corners, pulled towards two handles.
#[derive(Clone, Copy, Debug)]
pub struct Edge([[f64; 2]; 4]);

impl Edge {
    pub fn straight(from: [f64; 2], to: [f64; 2]) -> Self {
        let along = |t: f64| [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * t);
        Self([from, along(1.0 / 3.0), along(2.0 / 3.0), to])
    }

    pub fn curved(from: [f64; 2], handles: [[f64; 2]; 2], to: [f64; 2]) -> Self {
        Self([from, handles[0], handles[1], to])
    }

    fn at(&self, t: f64) -> [f64; 2] {
        let r = 1.0 - t;
        let weights = [r * r * r, 3.0 * r * r * t, 3.0 * r * t * t, t * t * t];
        [0, 1].map(|axis| (0..4).map(|k| weights[k] * self.0[k][axis]).sum())
    }

    fn length(&self) -> f64 {
        const STEPS: usize = 32;
        (0..STEPS)
            .map(|step| {
                let a = self.at(step as f64 / STEPS as f64);
                let b = self.at((step + 1) as f64 / STEPS as f64);
                (b[0] - a[0]).hypot(b[1] - a[1])
            })
            .sum()
    }
}

/// The roof's four edges on plan. South and north run with `u`, west and east with `v`, so south
/// and west start at the same corner.
#[derive(Clone, Copy, Debug)]
pub struct Outline {
    pub south: Edge,
    pub north: Edge,
    pub west: Edge,
    pub east: Edge,
}

impl Outline {
    pub fn rectangle(width: f64, depth: f64) -> Self {
        Self {
            south: Edge::straight([0.0, 0.0], [width, 0.0]),
            north: Edge::straight([0.0, depth], [width, depth]),
            west: Edge::straight([0.0, 0.0], [0.0, depth]),
            east: Edge::straight([width, 0.0], [width, depth]),
        }
    }

    /// The average length of the edges that run with `u`, and of those that run with `v`.
    pub fn sides(&self) -> [f64; 2] {
        [
            (self.south.length() + self.north.length()) / 2.0,
            (self.west.length() + self.east.length()) / 2.0,
        ]
    }

    fn at(&self, u: f64, v: f64) -> [f64; 2] {
        let (south, north) = (self.south.at(u), self.north.at(u));
        let (west, east) = (self.west.at(v), self.east.at(v));
        let corners = [
            [self.south.at(0.0), self.north.at(0.0)],
            [self.south.at(1.0), self.north.at(1.0)],
        ];
        [0, 1].map(|axis| {
            let across = (1.0 - v) * south[axis] + v * north[axis];
            let along = (1.0 - u) * west[axis] + u * east[axis];
            let bilinear = (1.0 - u) * ((1.0 - v) * corners[0][0][axis] + v * corners[0][1][axis])
                + u * ((1.0 - v) * corners[1][0][axis] + v * corners[1][1][axis]);
            across + along - bilinear
        })
    }
}

/// A height the surface should pass through, or near.
#[derive(Clone, Copy, Debug)]
pub struct Pin {
    pub u: f64,
    pub v: f64,
    pub height: f64,
}

/// Control points each way.
const CONTROLS: usize = 7;
const DEGREE: usize = 3;
/// Holds the height at zero wherever the pins leave it free.
const ANCHOR: f64 = 1e-9;

/// One thing the fit wants: these control heights, each times its factor, to add up to the target.
struct Term {
    row: Vec<(usize, f64)>,
    target: f64,
    weight: f64,
}

pub struct Surface {
    outline: Outline,
    /// Control heights, `u` first.
    heights: Vec<f64>,
}

impl Surface {
    /// Fits the height by least squares: how far it misses each pin, plus `smoothness` times how
    /// much it bends. At zero it passes through the pins, as long as there's one surface that can.
    pub fn fit(outline: Outline, pins: &[Pin], smoothness: f64) -> Self {
        let size = CONTROLS * CONTROLS;
        let mut terms: Vec<Term> = Vec::new();
        for pin in pins {
            let (along, across) = (basis(pin.u), basis(pin.v));
            let row = (0..size)
                .map(|at| (at, along[at / CONTROLS] * across[at % CONTROLS]))
                .collect();
            terms.push(Term {
                row,
                target: pin.height,
                weight: 1.0,
            });
        }
        // Bending: the change of slope between neighbouring control points, both ways.
        let places: Vec<f64> = (0..CONTROLS).map(greville).collect();
        for line in 0..CONTROLS {
            for middle in 1..CONTROLS - 1 {
                let before = 1.0 / (places[middle] - places[middle - 1]);
                let after = 1.0 / (places[middle + 1] - places[middle]);
                let change = [
                    (middle - 1, before),
                    (middle, -before - after),
                    (middle + 1, after),
                ];
                for with_u in [true, false] {
                    let row = change
                        .iter()
                        .map(|&(at, by)| {
                            let at = if with_u {
                                at * CONTROLS + line
                            } else {
                                line * CONTROLS + at
                            };
                            (at, by / CONTROLS as f64)
                        })
                        .collect();
                    terms.push(Term {
                        row,
                        target: 0.0,
                        weight: smoothness.max(1e-9),
                    });
                }
            }
        }

        let mut matrix = Banded::new(size, size - 1);
        let mut right = vec![0.0; size];
        for at in 0..size {
            matrix.add(at, at, ANCHOR);
        }
        for Term {
            row,
            target,
            weight,
        } in &terms
        {
            for &(i, a) in row {
                right[i] += weight * a * target;
                for &(j, b) in row.iter().filter(|&&(j, _)| j <= i) {
                    matrix.add(i, j, weight * a * b);
                }
            }
        }
        let heights = matrix
            .factorise()
            .expect("the anchor keeps every control point's height defined")
            .solve(right);
        Self { outline, heights }
    }

    pub fn outline(&self) -> &Outline {
        &self.outline
    }

    pub fn at(&self, u: f64, v: f64) -> Point {
        let [x, y] = self.outline.at(u, v);
        let (along, across) = (basis(u), basis(v));
        let height = (0..self.heights.len())
            .map(|at| self.heights[at] * along[at / CONTROLS] * across[at % CONTROLS])
            .sum();
        [x, y, height]
    }

    /// The unit normal, pointing up.
    pub fn normal(&self, u: f64, v: f64) -> Point {
        const STEP: f64 = 1e-4;
        let (u0, u1) = ((u - STEP).max(0.0), (u + STEP).min(1.0));
        let (v0, v1) = ((v - STEP).max(0.0), (v + STEP).min(1.0));
        let along = sub(self.at(u1, v), self.at(u0, v));
        let across = sub(self.at(u, v1), self.at(u, v0));
        let normal = cross(along, across);
        scale(normal, normal[2].signum() / length(normal))
    }

    /// The point `depth` below the surface, measured square to it.
    pub fn below(&self, u: f64, v: f64, depth: f64) -> Point {
        add(self.at(u, v), scale(self.normal(u, v), -depth))
    }
}

/// A knot of the clamped, evenly spaced knot vector.
fn knot(at: usize) -> f64 {
    let spans = (CONTROLS - DEGREE) as f64;
    (at.saturating_sub(DEGREE) as f64 / spans).min(1.0)
}

/// Where along the edge a control point sits: control heights equal to these make a straight line.
fn greville(control: usize) -> f64 {
    (1..=DEGREE).map(|k| knot(control + k)).sum::<f64>() / DEGREE as f64
}

/// Every control point's weight at `t`, by the Cox-de Boor recurrence.
fn basis(t: f64) -> [f64; CONTROLS] {
    let t = t.clamp(0.0, 1.0);
    let span = (DEGREE..CONTROLS)
        .rev()
        .find(|&at| knot(at) <= t)
        .unwrap_or(DEGREE);
    let mut near = [0.0; DEGREE + 1];
    near[0] = 1.0;
    for degree in 1..=DEGREE {
        let mut saved = 0.0;
        for (k, weight) in near.iter_mut().enumerate().take(degree) {
            let (right, left) = (knot(span + k + 1), knot(span + 1 + k - degree));
            let share = *weight / (right - left);
            *weight = saved + (right - t) * share;
            saved = (t - left) * share;
        }
        near[degree] = saved;
    }
    let mut all = [0.0; CONTROLS];
    all[span - DEGREE..=span].copy_from_slice(&near);
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basis_sums_to_one_and_reproduces_a_line() {
        for step in 0..=40 {
            let t = step as f64 / 40.0;
            let weights = basis(t);
            assert!((weights.iter().sum::<f64>() - 1.0).abs() < 1e-12);
            let line: f64 = (0..CONTROLS).map(|k| weights[k] * greville(k)).sum();
            assert!((line - t).abs() < 1e-12);
        }
    }

    #[test]
    fn passes_through_its_pins_when_nothing_smooths_it() {
        let pins = [
            (0.0, 0.0, 1.0),
            (1.0, 0.0, 2.0),
            (0.4, 0.6, 5.0),
            (0.0, 1.0, 0.5),
        ]
        .map(|(u, v, height)| Pin { u, v, height });
        let surface = Surface::fit(Outline::rectangle(10.0, 8.0), &pins, 0.0);
        for pin in pins {
            assert!((surface.at(pin.u, pin.v)[2] - pin.height).abs() < 1e-4);
        }
    }

    #[test]
    fn smoothing_leaves_a_plane_alone() {
        let plane = |u: f64, v: f64| 2.0 + 3.0 * u - v;
        let pins = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0), (0.3, 0.7)].map(|(u, v)| Pin {
            u,
            v,
            height: plane(u, v),
        });
        let surface = Surface::fit(Outline::rectangle(10.0, 8.0), &pins, 1.0);
        assert!((surface.at(0.6, 0.2)[2] - plane(0.6, 0.2)).abs() < 1e-4);
    }

    #[test]
    fn follows_its_curved_edges() {
        let mut outline = Outline::rectangle(10.0, 8.0);
        outline.south = Edge::curved([0.0, 0.0], [[3.0, -2.0], [7.0, -2.0]], [10.0, 0.0]);
        let surface = Surface::fit(outline, &[], 0.0);
        let [x, y, _] = surface.at(0.5, 0.0);
        assert!((x - 5.0).abs() < 1e-12 && (y + 1.5).abs() < 1e-12);
        assert_eq!(surface.at(0.5, 1.0)[1], 8.0);
    }
}
