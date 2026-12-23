//! The scale the surface is fitted on. Costs above the middle one are squeezed: how bad a bad design
//! is hardly matters, and one costing ten times the rest would otherwise flatten everything else.

#[derive(Clone, Copy, Debug)]
pub struct Scale {
    best: f64,
    middle: f64,
    /// From the best to the middle: one unit of the scale.
    unit: f64,
}

impl Scale {
    /// None without any costs.
    pub fn new(costs: impl Iterator<Item = f64>) -> Option<Self> {
        let mut costs: Vec<f64> = costs.collect();
        costs.sort_by(f64::total_cmp);
        let (&best, &middle) = (costs.first()?, costs.get(costs.len() / 2)?);
        let unit = if middle > best { middle - best } else { 1.0 };
        Some(Self { best, middle, unit })
    }

    pub fn to(self, cost: f64) -> f64 {
        let past = (cost - self.middle) / self.unit;
        let middle = (self.middle - self.best) / self.unit;
        middle + if past > 0.0 { past.ln_1p() } else { past }
    }

    pub fn from(self, height: f64) -> f64 {
        let past = height - (self.middle - self.best) / self.unit;
        self.middle + self.unit * if past > 0.0 { past.exp_m1() } else { past }
    }

    /// The difference between the best cost and the middle one.
    pub fn unit(self) -> f64 {
        self.unit
    }
}

#[cfg(test)]
mod tests {
    use super::Scale;

    #[test]
    fn squeezes_the_worst_and_comes_back() {
        let scale = Scale::new([10.0, 12.0, 14.0, 500.0].into_iter()).unwrap();
        assert_eq!(scale.to(10.0), 0.0);
        assert!(scale.to(500.0) < 6.0);
        for cost in [8.0, 10.0, 13.0, 500.0] {
            assert!((scale.from(scale.to(cost)) - cost).abs() < 1e-9);
        }
    }
}
