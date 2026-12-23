//! space-truss for JavaScript. Each method converts its arguments, calls `space-truss`, and converts the
//! answer; anything more belongs in that crate.

use serde::Deserialize;
use space_truss::{Edge, Failure, Formula, Layer, Loads, Model, Outline, Pin, Rates};
use wasm_bindgen::prelude::*;

/// A roof to design. Whatever isn't here is as in `space_truss::Roof::default`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Roof {
    /// South, north, west and east, each a Bézier curve's four points on plan, in metres.
    edges: [[[f64; 2]; 4]; 4],
    /// `u`, `v` and a height in metres.
    pins: Vec<[f64; 3]>,
    /// `u` and `v`.
    columns: Vec<[f64; 2]>,
    /// In kN/m².
    snow: f64,
    wind_up: f64,
    wind_down: f64,
    steel_price: f64,
    joint_price: f64,
    /// The depth's formula.
    depth: String,
}

#[wasm_bindgen]
pub struct RoofModel {
    model: Model,
    letters: String,
}

#[wasm_bindgen]
impl RoofModel {
    /// Throws if the depth's formula can't be read, saying why.
    #[wasm_bindgen(constructor)]
    pub fn new(roof: JsValue) -> Result<RoofModel, JsError> {
        let roof: Roof = serde_wasm_bindgen::from_value(roof)?;
        let depth = Formula::parse(&roof.depth)?;
        let [south, north, west, east] = roof
            .edges
            .map(|[from, a, b, to]| Edge::curved(from, [a, b], to));
        let pins = roof.pins.iter().map(|&[u, v, height]| Pin { u, v, height });
        let other = space_truss::Roof::default();
        let roof = space_truss::Roof {
            outline: Outline {
                south,
                north,
                west,
                east,
            },
            pins: pins.collect(),
            supports: roof.columns,
            loads: Loads {
                snow: roof.snow,
                wind_up: roof.wind_up,
                wind_down: roof.wind_down,
                ..other.loads
            },
            rates: Rates {
                steel: roof.steel_price,
                node: roof.joint_price,
            },
            ..other
        };
        Ok(RoofModel {
            letters: depth.parameters().iter().collect(),
            model: Model::new(roof, depth),
        })
    }

    /// The formula's letters that need values, in alphabetical order.
    pub fn letters(&self) -> String {
        self.letters.clone()
    }

    /// The roof's surface: `steps` + 1 points each way, `u` first, as x, y and z in turn.
    pub fn surface(&self, steps: usize) -> Vec<f32> {
        let along = |at: usize| at as f64 / steps as f64;
        (0..=steps)
            .flat_map(|i| (0..=steps).map(move |j| (along(i), along(j))))
            .flat_map(|(u, v)| self.model.surface().at(u, v))
            .map(|x| x as f32)
            .collect()
    }

    /// One shape before it's sized. `values` holds one for each letter. `undefined` if it
    /// can't be laid out.
    pub fn layout(&self, bays: usize, values: &[f64]) -> Result<Option<Layout>, JsError> {
        self.check(bays, values)?;
        let truss = self.model.layout(bays, values).ok();
        Ok(truss.map(|truss| Layout { truss }))
    }

    /// One shape sized and costed: a whole test.
    pub fn test(&self, bays: usize, values: &[f64]) -> Result<Tested, JsError> {
        self.check(bays, values)?;
        Ok(Tested {
            result: self.model.evaluate(bays, values),
        })
    }

    fn check(&self, bays: usize, values: &[f64]) -> Result<(), JsError> {
        if bays == 0 || values.len() != self.letters.chars().count() {
            return Err(JsError::new(
                "a shape needs bays, and a value for each letter",
            ));
        }
        Ok(())
    }
}

#[wasm_bindgen]
pub struct Layout {
    truss: space_truss::Truss,
}

#[wasm_bindgen]
impl Layout {
    /// x, y and z in turn, in metres.
    pub fn nodes(&self) -> Vec<f32> {
        self.truss
            .nodes
            .iter()
            .flatten()
            .map(|&x| x as f32)
            .collect()
    }

    /// The two nodes each member joins.
    pub fn ends(&self) -> Vec<u32> {
        let ends = self.truss.members.iter().flat_map(|member| member.ends);
        ends.map(|node| node as u32).collect()
    }

    /// Each member's layer: 0 top, 1 bottom, 2 web.
    pub fn layers(&self) -> Vec<u8> {
        let layer = |layer| match layer {
            Layer::Top => 0,
            Layer::Bottom => 1,
            Layer::Web => 2,
        };
        let members = self.truss.members.iter();
        members.map(|member| layer(member.layer)).collect()
    }

    /// The node on each column.
    pub fn supports(&self) -> Vec<u32> {
        self.truss
            .supports
            .iter()
            .map(|&node| node as u32)
            .collect()
    }
}

/// What a test found. Its numbers are `undefined`, and its lists empty, if the shape can't be built.
#[wasm_bindgen]
pub struct Tested {
    result: Result<space_truss::Design, Failure>,
}

#[wasm_bindgen]
impl Tested {
    pub fn cost(&self) -> Option<f64> {
        self.design().map(|design| design.cost)
    }

    /// Tubes and purlins, in kilograms.
    pub fn steel(&self) -> Option<f64> {
        self.design().map(|design| design.steel + design.purlins)
    }

    pub fn joints(&self) -> Option<usize> {
        self.design().map(|design| design.truss.nodes.len())
    }

    /// How many times the truss was analysed on the way.
    pub fn analyses(&self) -> Option<usize> {
        self.design().map(|design| design.analyses)
    }

    /// How far it sags, over how far it may.
    pub fn sag(&self) -> Option<f64> {
        self.design()
            .map(|design| design.deflection / design.deflection_limit)
    }

    /// Each member's tube, by its outside diameter in millimetres.
    pub fn diameters(&self) -> Vec<f32> {
        let sections = self
            .design()
            .into_iter()
            .flat_map(|design| &design.sections);
        sections.map(|section| section.diameter as f32).collect()
    }

    /// Each member's largest force in kN, positive when it's stretched.
    pub fn forces(&self) -> Vec<f32> {
        let forces = self.design().into_iter().flat_map(|design| &design.forces);
        forces
            .map(|force| {
                if force.tension > force.compression {
                    force.tension as f32
                } else {
                    -force.compression as f32
                }
            })
            .collect()
    }

    /// Why it can't be built, or `undefined` if it can: "folds", "weak", "sags", "crowded",
    /// "depthless" or "unsettled".
    pub fn failure(&self) -> Option<String> {
        let why = match self.result.as_ref().err()? {
            Failure::Mechanism { .. } => "folds",
            Failure::TooWeak { .. } => "weak",
            Failure::TooFlexible => "sags",
            Failure::TooFewNodes => "crowded",
            Failure::NoDepth => "depthless",
            Failure::Unsettled => "unsettled",
        };
        Some(why.to_string())
    }

    /// The member no tube is strong enough for, if that's why.
    #[wasm_bindgen(js_name = weakMember)]
    pub fn weak_member(&self) -> Option<usize> {
        match self.result.as_ref().err()? {
            Failure::TooWeak { member } => Some(*member),
            _ => None,
        }
    }

    fn design(&self) -> Option<&space_truss::Design> {
        self.result.as_ref().ok()
    }
}
