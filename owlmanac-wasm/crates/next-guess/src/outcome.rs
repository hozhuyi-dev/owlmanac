//! What a test found.

/// The result of testing one design.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// It has a cost, and uses this much of each limit: 1 is all of it, and more breaks it. Every
    /// test of a search reports the same limits in the same order. None at all is fine.
    Tested { cost: f64, uses: Vec<f64> },
    /// It couldn't be worked out, so there's nothing to say but that it failed.
    Failed,
}

/// The slack allowed on a limit, for rounding.
const SLACK: f64 = 1e-9;

impl Outcome {
    /// A design with no limits to keep to.
    pub fn cost(cost: f64) -> Self {
        Self::Tested {
            cost,
            uses: Vec::new(),
        }
    }

    /// The cost, if the design keeps to every limit.
    pub fn passing(&self) -> Option<f64> {
        match self {
            Self::Tested { cost, uses } if uses.iter().all(|&used| used <= 1.0 + SLACK) => {
                Some(*cost)
            }
            _ => None,
        }
    }

    /// For putting designs in order, best first: those that pass by cost, then those that don't by
    /// how far they are from passing, then those that failed outright.
    pub fn rank(&self) -> (u8, f64) {
        match (self.passing(), self) {
            (Some(cost), _) => (0, cost),
            (None, Self::Tested { uses, .. }) => (1, uses.iter().copied().fold(0.0, f64::max)),
            (None, Self::Failed) => (2, 0.0),
        }
    }

    /// Numbers that aren't numbers are a failure.
    pub(crate) fn checked(self) -> Self {
        match &self {
            Self::Tested { cost, uses }
                if !cost.is_finite() || uses.iter().any(|used| !used.is_finite()) =>
            {
                Self::Failed
            }
            _ => self,
        }
    }
}

/// Whether `a` ranks before `b`.
pub(crate) fn better(a: &Outcome, b: &Outcome) -> bool {
    a.rank() < b.rank()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dear_design_that_passes_beats_a_cheap_one_that_does_not() {
        let tested = |cost, used| Outcome::Tested {
            cost,
            uses: vec![0.2, used],
        };
        let order = [
            tested(5.0, 1.0),
            tested(9.0, 0.5),
            tested(1.0, 1.1),
            tested(1.0, 3.0),
        ];
        assert!(order.windows(2).all(|pair| better(&pair[0], &pair[1])));
        assert!(better(&order[3], &Outcome::Failed));
        assert_eq!(Outcome::cost(f64::NAN).checked(), Outcome::Failed);
        assert_eq!(tested(1.0, f64::INFINITY).checked(), Outcome::Failed);
    }
}
