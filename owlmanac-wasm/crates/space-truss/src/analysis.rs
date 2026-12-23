//! Linear analysis of a pin-jointed frame: each member is one bar element, which only stretches or
//! shortens along its length.

use crate::eurocode::Steel;
use crate::geometry::{Point, dot, scale, sub};
use crate::matrix::{Banded, Cholesky};

/// Any pin-jointed frame: nodes, members between them, and which ways each node is held.
#[derive(Clone, Copy)]
pub struct Frame<'a> {
    pub nodes: &'a [Point],
    pub members: &'a [[usize; 2]],
    pub held: &'a [[bool; 3]],
}

/// The frame can move without stretching anything, first noticed at this node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mechanism {
    pub node: usize,
}

/// A frame ready to be loaded, any number of times.
pub struct Analysis {
    /// Each member's direction and stiffness EA/L.
    bars: Vec<(Point, f64)>,
    members: Vec<[usize; 2]>,
    /// Each node's place among the unknown movements, or None where it's held.
    unknowns: Vec<[Option<usize>; 3]>,
    factor: Cholesky,
}

impl Analysis {
    /// `areas` is each member's cross-section, in m².
    pub fn new(frame: Frame, areas: impl Iterator<Item = f64>) -> Result<Self, Mechanism> {
        let mut owners = Vec::new();
        let unknowns: Vec<[Option<usize>; 3]> = (0..frame.nodes.len())
            .map(|node| {
                frame.held[node].map(|held| {
                    (!held).then(|| {
                        owners.push(node);
                        owners.len() - 1
                    })
                })
            })
            .collect();
        let half = frame
            .members
            .iter()
            .map(|ends| {
                let places = || ends.iter().flat_map(|&end| unknowns[end]).flatten();
                places().max().unwrap_or(0) - places().min().unwrap_or(0)
            })
            .max()
            .unwrap_or(0);

        let mut matrix = Banded::new(owners.len(), half.max(2));
        let mut bars = Vec::with_capacity(frame.members.len());
        for (&[a, b], area) in frame.members.iter().zip(areas) {
            let line = sub(frame.nodes[b], frame.nodes[a]);
            let length = dot(line, line).sqrt();
            let direction = scale(line, 1.0 / length);
            let stiffness = Steel::E * area / length;
            bars.push((direction, stiffness));
            let ends = [(a, -1.0), (b, 1.0)];
            for (row_node, row_sign) in ends {
                for (column_node, column_sign) in ends {
                    for i in 0..3 {
                        for j in 0..3 {
                            if let (Some(row), Some(column)) =
                                (unknowns[row_node][i], unknowns[column_node][j])
                                && column <= row
                            {
                                let share = row_sign * column_sign * direction[i] * direction[j];
                                matrix.add(row, column, stiffness * share);
                            }
                        }
                    }
                }
            }
        }
        let factor = matrix.factorise().map_err(|singular| Mechanism {
            node: owners[singular.0],
        })?;
        Ok(Self {
            bars,
            members: frame.members.to_vec(),
            unknowns,
            factor,
        })
    }

    /// How far each node moves, in metres, under a force on each node, in kN.
    pub fn movements(&self, forces: &[Point]) -> Vec<Point> {
        let mut right = Vec::new();
        for (unknowns, force) in self.unknowns.iter().zip(forces) {
            for axis in 0..3 {
                if unknowns[axis].is_some() {
                    right.push(force[axis]);
                }
            }
        }
        let solved = self.factor.solve(right);
        self.unknowns
            .iter()
            .map(|unknowns| unknowns.map(|at| at.map_or(0.0, |at| solved[at])))
            .collect()
    }

    /// The axial force in each member for these movements, in kN: tension positive.
    pub fn axial(&self, movements: &[Point]) -> Vec<f64> {
        self.members
            .iter()
            .zip(&self.bars)
            .map(|(&[a, b], &(direction, stiffness))| {
                stiffness * dot(sub(movements[b], movements[a]), direction)
            })
            .collect()
    }
}
