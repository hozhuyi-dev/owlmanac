//! Member checks to EN 1993-1-1, for a hot finished tube carrying axial force and its own weight.
//! The partial factors are the recommended ones, both 1.0, and are left out.

use crate::catalogue::Section;
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug)]
pub struct Steel {
    /// In kN/m², so S355 is 355,000.
    pub yield_strength: f64,
}

impl Steel {
    pub const S355: Self = Self {
        yield_strength: 355e3,
    };
    /// Young's modulus, in kN/m².
    pub const E: f64 = 210e6;
}

/// The full section at yield (6.2.3).
pub fn tension_resistance(section: &Section, steel: Steel) -> f64 {
    section.area * steel.yield_strength
}

/// Flexural buckling of a strut pinned at both ends (6.3.1). None for a class 4 tube (Table 5.2),
/// whose wall would buckle first and which these rules don't cover.
pub fn compression_resistance(section: &Section, length: f64, steel: Steel) -> Option<f64> {
    let epsilon_squared = 235e3 / steel.yield_strength;
    if section.diameter / section.thickness > 90.0 * epsilon_squared {
        return None;
    }
    // Table 6.2: hot finished hollow sections take curve a, or a0 from S460.
    let imperfection = if steel.yield_strength < 460e3 {
        0.21
    } else {
        0.13
    };
    let slenderness = slenderness(section, length, steel);
    let reduction = if slenderness <= 0.2 {
        1.0
    } else {
        let phi = 0.5 * (1.0 + imperfection * (slenderness - 0.2) + slenderness.powi(2));
        1.0 / (phi + (phi.powi(2) - slenderness.powi(2)).sqrt())
    };
    Some(reduction * section.area * steel.yield_strength)
}

/// The slenderness of 6.3.1.2, on the scale where 1 is a strut whose Euler load is its yield load.
fn slenderness(section: &Section, length: f64, steel: Steel) -> f64 {
    length / section.radius_of_gyration / PI * (steel.yield_strength / Steel::E).sqrt()
}

/// What a member has to carry: its largest tension and compression (both positive, in kN), and the
/// bending from its own weight, in kNm.
#[derive(Clone, Copy, Debug, Default)]
pub struct Demand {
    pub tension: f64,
    pub compression: f64,
    pub moment: f64,
}

/// How much of a member's strength its demand uses: 1 is all of it. None for a tube past class 2,
/// whose wall is too thin to count on its full plastic bending strength.
///
/// Compression with bending is 6.3.3 with the factors of Annex B, for a pinned member under a uniform
/// load. Tension with bending is the simple sum of 6.2.1(7), which is on the safe side.
pub fn utilisation(section: &Section, length: f64, demand: Demand, steel: Steel) -> Option<f64> {
    /// Table B.3, for a uniform load between pinned ends.
    const UNIFORM_LOAD: f64 = 0.95;
    if section.diameter / section.thickness > 70.0 * 235e3 / steel.yield_strength {
        return None;
    }
    let bending = demand.moment / (section.plastic_modulus * steel.yield_strength);
    let stretched = demand.tension / tension_resistance(section, steel) + bending;
    let squashed = demand.compression / compression_resistance(section, length, steel)?;
    let growth = (slenderness(section, length, steel) - 0.2).clamp(0.0, 0.8);
    let interaction = UNIFORM_LOAD * (1.0 + growth * squashed);
    Some(stretched.max(squashed + interaction * bending))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Example 6.7 of the Designers' Guide to Eurocode 3: a 244.5 × 10 tube, 4 m long, in S355.
    /// SDC Verifier's published run of it gives 2615.3 kN squashed and 2296.0 kN buckled.
    #[test]
    fn matches_the_worked_example() {
        let tube = Section::new(244.5, 10.0);
        assert!((tension_resistance(&tube, Steel::S355) - 2615.3).abs() < 1.0);
        let buckling = compression_resistance(&tube, 4.0, Steel::S355).unwrap();
        assert!((buckling - 2296.0).abs() < 1.0, "{buckling}");
    }

    #[test]
    fn a_long_strut_approaches_its_euler_load() {
        let tube = Section::new(60.3, 4.0);
        let euler = |length: f64| {
            PI.powi(2) * Steel::E * tube.area * (tube.radius_of_gyration / length).powi(2)
        };
        let resistance = compression_resistance(&tube, 30.0, Steel::S355).unwrap();
        assert!(resistance < euler(30.0) && resistance > 0.97 * euler(30.0));
    }

    /// Worked by hand: slenderness 1.65, buckling resistance 193.9 kN, bending resistance 26.15 kNm.
    #[test]
    fn own_weight_adds_to_buckling() {
        let tube = Section::new(139.7, 4.0);
        let used = |compression, moment| {
            let demand = Demand {
                tension: 0.0,
                compression,
                moment,
            };
            utilisation(&tube, 6.0, demand, Steel::S355).unwrap()
        };
        let buckling = compression_resistance(&tube, 6.0, Steel::S355).unwrap();
        assert!((used(buckling, 0.0) - 1.0).abs() < 1e-12);
        // Bending alone: a tenth of the bending resistance uses a tenth of the strength.
        assert!((used(0.0, 2.615) - 0.1).abs() < 1e-3);
        // At half its buckling load, the moment counts for 0.95 × (1 + 0.8 × 0.5) = 1.33 times itself.
        assert!((used(buckling / 2.0, 2.615) - 0.633).abs() < 1e-3);
    }

    #[test]
    fn every_stocked_tube_can_be_checked() {
        let demand = Demand::default();
        assert!(
            crate::catalogue::catalogue().iter().all(|tube| utilisation(
                tube,
                3.0,
                demand,
                Steel::S355
            )
            .is_some())
        );
    }

    #[test]
    fn refuses_a_class_4_tube() {
        assert_eq!(
            compression_resistance(&Section::new(323.9, 5.0), 3.0, Steel::S355),
            None
        );
    }
}
