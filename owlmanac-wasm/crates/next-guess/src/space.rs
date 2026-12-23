//! What can be varied, and how far. Searches work on a unit cube, where every parameter runs from 0
//! to 1; designs are in the parameters' own units.

use crate::random::Rng;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parameter {
    pub low: f64,
    pub high: f64,
    /// Its values are this far apart, counted from `low`. None if it can take any value.
    pub step: Option<f64>,
}

impl Parameter {
    pub fn continuous(low: f64, high: f64) -> Self {
        Self {
            low,
            high,
            step: None,
        }
    }

    pub fn stepped(low: f64, high: f64, step: f64) -> Self {
        Self {
            low,
            high,
            step: Some(step),
        }
    }

    pub fn whole(low: i32, high: i32) -> Self {
        Self::stepped(low.into(), high.into(), 1.0)
    }

    /// The nearest value it can take.
    fn snap(&self, value: f64) -> f64 {
        let value = value.clamp(self.low, self.high);
        match self.step {
            None => value,
            Some(step) => {
                let last = ((self.high - self.low) / step + 1e-9).floor();
                self.low + ((value - self.low) / step).round().min(last) * step
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Space {
    parameters: Vec<Parameter>,
}

/// Designs closer than this in every parameter, on the unit cube, are the same design.
const SAME: f64 = 1e-6;

impl Space {
    /// Panics unless every parameter's `low` is below its `high` and its step is positive.
    pub fn new(parameters: Vec<Parameter>) -> Self {
        assert!(!parameters.is_empty(), "nothing to vary");
        for parameter in &parameters {
            assert!(parameter.low < parameter.high, "{parameter:?} has no range");
            assert!(
                parameter.step.is_none_or(|step| step > 0.0),
                "{parameter:?} has no step"
            );
        }
        Self { parameters }
    }

    pub fn dimensions(&self) -> usize {
        self.parameters.len()
    }

    /// The design at a point of the unit cube, on values the parameters can take.
    pub fn design(&self, point: &[f64]) -> Vec<f64> {
        self.each(point, |parameter, t| {
            parameter.snap(parameter.low + t * (parameter.high - parameter.low))
        })
    }

    pub fn point(&self, design: &[f64]) -> Vec<f64> {
        self.each(design, |parameter, value| {
            (value - parameter.low) / (parameter.high - parameter.low)
        })
    }

    /// The point on the unit cube of the design nearest this one.
    pub fn snap(&self, point: &[f64]) -> Vec<f64> {
        self.point(&self.design(point))
    }

    pub fn random_point(&self, rng: &mut Rng) -> Vec<f64> {
        let point: Vec<f64> = self.parameters.iter().map(|_| rng.unit()).collect();
        self.snap(&point)
    }

    /// A random point that isn't one of `tested`, or None if it can't find one.
    pub fn untested_point(&self, tested: &[Vec<f64>], rng: &mut Rng) -> Option<Vec<f64>> {
        const TRIES: usize = 10_000;
        (0..TRIES)
            .map(|_| self.random_point(rng))
            .find(|point| !contains(tested, point))
    }

    fn each(&self, values: &[f64], to: impl Fn(&Parameter, f64) -> f64) -> Vec<f64> {
        assert_eq!(
            values.len(),
            self.parameters.len(),
            "one value per parameter"
        );
        self.parameters
            .iter()
            .zip(values)
            .map(|(parameter, &value)| to(parameter, value))
            .collect()
    }
}

pub fn contains(points: &[Vec<f64>], point: &[f64]) -> bool {
    points
        .iter()
        .any(|other| other.iter().zip(point).all(|(a, b)| (a - b).abs() < SAME))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn designs_land_on_values_that_exist() {
        let space = Space::new(vec![
            Parameter::whole(4, 16),
            Parameter::stepped(0.4, 4.05, 0.1),
            Parameter::continuous(-1.0, 1.0),
        ]);
        let design = space.design(&[0.5, 1.0, 0.25]);
        assert_eq!(design[0], 10.0);
        assert!(
            (design[1] - 4.0).abs() < 1e-12,
            "past the last step there's nothing"
        );
        assert_eq!(design[2], -0.5);
        assert!(contains(
            &[space.snap(&space.point(&design))],
            &space.point(&design)
        ));
    }
}
