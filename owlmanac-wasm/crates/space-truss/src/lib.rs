//! A space truss roof: from an outline and a few pinned heights to a sized, costed truss. The public
//! API speaks of roofs, sections and forces, and knows nothing of optimisation. Start reading at
//! `model.rs`. Units are metres, kilonewtons and kilograms throughout.

#![forbid(unsafe_code)]

mod analysis;
mod catalogue;
mod eurocode;
mod formula;
mod geometry;
mod loads;
mod matrix;
mod model;
mod sizing;
mod surface;
mod truss;

pub use analysis::{Analysis, Frame, Mechanism};
pub use catalogue::{Section, catalogue};
pub use eurocode::{Demand, Steel, compression_resistance, tension_resistance, utilisation};
pub use formula::{Formula, FormulaError, Place};
pub use geometry::Point;
pub use loads::Loads;
pub use model::{Design, Model, Rates, Roof};
pub use sizing::Failure;
pub use surface::{Edge, Outline, Pin, Surface};
pub use truss::{Bearing, Layer, Member, Panel, Truss};
