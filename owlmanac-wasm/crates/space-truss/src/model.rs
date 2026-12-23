//! A roof to design, and the one question asked of it: what does this shape cost?

use crate::catalogue::{Section, catalogue};
use crate::eurocode::{Demand, Steel};
use crate::formula::Formula;
use crate::loads::{Loads, area, on_roof};
use crate::sizing::{Failure, Sizer};
use crate::surface::{Outline, Pin, Surface};
use crate::truss::{Bearing, Truss, furthest};

/// Everything about the roof that isn't being optimised.
#[derive(Clone, Debug)]
pub struct Roof {
    pub outline: Outline,
    pub pins: Vec<Pin>,
    /// How far the surface may miss its pins to bend less. Zero passes through them.
    pub smoothness: f64,
    /// Where the columns are, as `u` and `v`.
    pub supports: Vec<[f64; 2]>,
    pub bearing: Bearing,
    pub loads: Loads,
    pub steel: Steel,
    /// The most slender a member may be, as its length over its radius of gyration. Eurocode 3 sets no
    /// limit, but without one a lightly loaded member can be a 9 m long, 42 mm tube.
    pub slenderness: f64,
    /// Purlins span between nodes, so they weigh more the further apart nodes are: kg/m² of roof, for
    /// each metre of bay. Their weight on the truss is part of the permanent load.
    pub purlins: f64,
    /// The roof may sag by its span over this. The span is twice the furthest any point is from a column.
    pub span_over_deflection: f64,
    pub rates: Rates,
}

/// Costs, in any one currency.
#[derive(Clone, Copy, Debug)]
pub struct Rates {
    /// Per kilogram of tube, fabricated and erected.
    pub steel: f64,
    /// Per node, for making the joint.
    pub node: f64,
}

impl Default for Roof {
    /// 40 × 30 m, gently domed, on six columns, in S355. The rates are placeholders: only their
    /// ratio moves the best shape. There's no snow, and no wind pressing down: up to about 0.4 kN/m²
    /// it would change next to nothing, as maintenance needs that much strength anyway.
    fn default() -> Self {
        let edge = [0.0, 0.5, 1.0];
        let pins = edge
            .iter()
            .flat_map(|&u| edge.map(|v| (u, v)))
            .map(|(u, v)| Pin {
                u,
                v,
                height: if (u, v) == (0.5, 0.5) { 3.0 } else { 0.0 },
            })
            .collect();
        Self {
            outline: Outline::rectangle(40.0, 30.0),
            pins,
            smoothness: 1e-4,
            supports: vec![
                [0.1, 0.1],
                [0.5, 0.1],
                [0.9, 0.1],
                [0.1, 0.9],
                [0.5, 0.9],
                [0.9, 0.9],
            ],
            bearing: Bearing::Sliding,
            loads: Loads {
                permanent: 0.5,
                maintenance: 0.4,
                snow: 0.0,
                wind_up: 0.8,
                wind_down: 0.0,
            },
            steel: Steel::S355,
            slenderness: 200.0,
            purlins: 1.0,
            span_over_deflection: 250.0,
            rates: Rates {
                steel: 4.0,
                node: 150.0,
            },
        }
    }
}

pub struct Model {
    roof: Roof,
    surface: Surface,
    depth: Formula,
    /// The furthest any node may move, in metres.
    limit: f64,
}

/// A shape, laid out and sized.
pub struct Design {
    pub truss: Truss,
    pub sections: Vec<Section>,
    pub forces: Vec<Demand>,
    /// In metres.
    pub deflection: f64,
    pub deflection_limit: f64,
    /// The truss, in kilograms.
    pub steel: f64,
    /// In kilograms.
    pub purlins: f64,
    pub cost: f64,
    pub analyses: usize,
}

impl Model {
    pub fn new(roof: Roof, depth: Formula) -> Self {
        let surface = Surface::fit(roof.outline, &roof.pins, roof.smoothness);
        let columns: Vec<_> = roof
            .supports
            .iter()
            .map(|&[u, v]| surface.at(u, v))
            .collect();
        let limit = 2.0 * furthest(&surface, &columns) / roof.span_over_deflection;
        Self {
            roof,
            surface,
            depth,
            limit,
        }
    }

    pub fn surface(&self) -> &Surface {
        &self.surface
    }

    /// One shape before it's sized: how many bays along the longer side, and a value for each of the
    /// depth formula's parameters.
    pub fn layout(&self, bays: usize, depth: &[f64]) -> Result<Truss, Failure> {
        Truss::new(
            &self.surface,
            &self.roof.supports,
            self.roof.bearing,
            bays,
            &self.depth,
            depth,
        )
    }

    /// Lays out, sizes and costs one shape, given as for `layout`.
    pub fn evaluate(&self, bays: usize, depth: &[f64]) -> Result<Design, Failure> {
        let truss = self.layout(bays, depth)?;
        let ends: Vec<[usize; 2]> = truss.members.iter().map(|member| member.ends).collect();
        let sized = Sizer {
            truss: &truss,
            ends: &ends,
            roof_loads: &on_roof(&truss, self.roof.loads),
            catalogue: catalogue(),
            steel: self.roof.steel,
            slenderness: self.roof.slenderness,
            limit: self.limit,
        }
        .size()?;
        let sections: Vec<Section> = sized.sections.iter().map(|&at| catalogue()[at]).collect();
        let [along, across] = self.surface.outline().sides();
        let bay = along.max(across) / bays as f64;
        let purlins = self.roof.purlins * bay * area(&truss);
        let steel: f64 = truss
            .members
            .iter()
            .zip(&sections)
            .map(|(member, section)| member.length * section.mass)
            .sum();
        Ok(Design {
            cost: (steel + purlins) * self.roof.rates.steel
                + truss.nodes.len() as f64 * self.roof.rates.node,
            steel,
            purlins,
            sections,
            forces: sized.forces,
            deflection: sized.deflection,
            deflection_limit: self.limit,
            analyses: sized.analyses,
            truss,
        })
    }
}
