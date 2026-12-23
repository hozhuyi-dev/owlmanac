//! The circular hollow sections members are picked from: a shortlist of common sizes from the
//! standard range (EN 10210-2), as a fabricator would stock, not every size made.

use std::f64::consts::PI;
use std::sync::OnceLock;

/// Kilograms per cubic metre.
const DENSITY: f64 = 7850.0;

/// Outside diameter and wall thickness, in millimetres.
const SIZES: [(f64, f64); 36] = [
    (42.4, 3.2),
    (48.3, 3.2),
    (60.3, 3.2),
    (60.3, 4.0),
    (76.1, 3.2),
    (76.1, 4.0),
    (88.9, 3.2),
    (88.9, 4.0),
    (88.9, 5.0),
    (114.3, 3.6),
    (114.3, 5.0),
    (114.3, 6.3),
    (139.7, 4.0),
    (139.7, 5.0),
    (139.7, 6.3),
    (139.7, 8.0),
    (168.3, 5.0),
    (168.3, 6.3),
    (168.3, 8.0),
    (168.3, 10.0),
    (193.7, 6.3),
    (193.7, 8.0),
    (193.7, 10.0),
    (219.1, 6.3),
    (219.1, 8.0),
    (219.1, 10.0),
    (219.1, 12.5),
    (244.5, 8.0),
    (244.5, 10.0),
    (244.5, 12.5),
    (273.0, 10.0),
    (273.0, 12.5),
    (273.0, 16.0),
    (323.9, 10.0),
    (323.9, 12.5),
    (323.9, 16.0),
];

/// A tube. Sizes are in millimetres, as they're named; properties in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    pub diameter: f64,
    pub thickness: f64,
    pub area: f64,
    pub radius_of_gyration: f64,
    pub plastic_modulus: f64,
    /// Kilograms per metre.
    pub mass: f64,
}

impl Section {
    pub fn new(diameter: f64, thickness: f64) -> Self {
        let outer = diameter / 1000.0;
        let inner = outer - 2.0 * thickness / 1000.0;
        let area = PI / 4.0 * (outer.powi(2) - inner.powi(2));
        Self {
            diameter,
            thickness,
            area,
            radius_of_gyration: (outer.powi(2) + inner.powi(2)).sqrt() / 4.0,
            plastic_modulus: (outer.powi(3) - inner.powi(3)) / 6.0,
            mass: area * DENSITY,
        }
    }
}

/// The shortlist, lightest first.
pub fn catalogue() -> &'static [Section] {
    static SECTIONS: OnceLock<Vec<Section>> = OnceLock::new();
    SECTIONS.get_or_init(|| {
        let mut sections = SIZES.map(|(d, t)| Section::new(d, t)).to_vec();
        sections.sort_by(|a, b| a.mass.total_cmp(&b.mass));
        sections
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Masses as published at eurocodeapplied.com/design/en1993/chs-design-properties.
    #[test]
    fn masses_match_the_published_table() {
        for (diameter, thickness, published) in [
            (42.4, 3.2, 3.09),
            (48.3, 3.2, 3.56),
            (60.3, 4.0, 5.55),
            (88.9, 5.0, 10.3),
            (114.3, 6.3, 16.8),
            (139.7, 8.0, 26.0),
            (168.3, 6.3, 25.2),
            (193.7, 10.0, 45.3),
            (219.1, 12.5, 63.7),
            (244.5, 10.0, 57.8),
            (273.0, 16.0, 101.4),
            (323.9, 16.0, 121.5),
        ] {
            let mass = Section::new(diameter, thickness).mass;
            assert!(
                (mass - published).abs() <= 0.051,
                "{diameter}x{thickness}: {mass}"
            );
        }
    }
}
