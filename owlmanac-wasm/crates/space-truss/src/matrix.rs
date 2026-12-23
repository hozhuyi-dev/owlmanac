//! A symmetric positive definite matrix stored as a band, and its Cholesky factor. A truss whose
//! nodes are numbered line by line only couples nearby numbers, so the band is narrow.

/// The lower half of a symmetric matrix: row `i` holds columns `i - half ..= i`.
pub struct Banded {
    size: usize,
    half: usize,
    rows: Vec<f64>,
}

pub struct Cholesky(Banded);

/// The row whose pivot vanished: the matrix is singular, or as good as.
#[derive(Debug, PartialEq, Eq)]
pub struct Singular(pub usize);

/// A pivot smaller than this fraction of its original diagonal is rounding error, not stiffness.
const VANISHED: f64 = 1e-10;

impl Banded {
    pub fn new(size: usize, half: usize) -> Self {
        Self {
            size,
            half,
            rows: vec![0.0; size * (half + 1)],
        }
    }

    fn at(&self, row: usize, column: usize) -> usize {
        row * (self.half + 1) + column + self.half - row
    }

    /// Adds to an entry on or below the diagonal.
    pub fn add(&mut self, row: usize, column: usize, value: f64) {
        debug_assert!(column <= row && row - column <= self.half);
        let at = self.at(row, column);
        self.rows[at] += value;
    }

    pub fn factorise(mut self) -> Result<Cholesky, Singular> {
        for row in 0..self.size {
            let first = row.saturating_sub(self.half);
            let diagonal = self.rows[self.at(row, row)];
            for column in first..=row {
                let from = first.max(column.saturating_sub(self.half));
                let a = &self.rows[self.at(row, from)..self.at(row, column)];
                let b = &self.rows[self.at(column, from)..self.at(column, column)];
                let sum = dot(a, b);
                let at = self.at(row, column);
                let left = self.rows[at] - sum;
                self.rows[at] = if column < row {
                    left / self.rows[self.at(column, column)]
                } else if left > diagonal * VANISHED {
                    left.sqrt()
                } else {
                    return Err(Singular(row));
                };
            }
        }
        Ok(Cholesky(self))
    }
}

/// The factorisation's inner loop. Summing in eight lanes lets the compiler use SIMD, which it can't for
/// a plain sum, as that would change the order of the additions.
fn dot(a: &[f64], b: &[f64]) -> f64 {
    const LANES: usize = 8;
    let (a, a_rest) = a.as_chunks::<LANES>();
    let (b, b_rest) = b.as_chunks::<LANES>();
    let mut lanes = [0.0; LANES];
    for (a, b) in a.iter().zip(b) {
        for lane in 0..LANES {
            lanes[lane] += a[lane] * b[lane];
        }
    }
    let rest: f64 = a_rest.iter().zip(b_rest).map(|(a, b)| a * b).sum();
    lanes.iter().sum::<f64>() + rest
}

impl Cholesky {
    pub fn solve(&self, mut b: Vec<f64>) -> Vec<f64> {
        let Self(l) = self;
        for row in 0..l.size {
            let first = row.saturating_sub(l.half);
            for column in first..row {
                b[row] -= l.rows[l.at(row, column)] * b[column];
            }
            b[row] /= l.rows[l.at(row, row)];
        }
        for row in (0..l.size).rev() {
            b[row] /= l.rows[l.at(row, row)];
            for column in row.saturating_sub(l.half)..row {
                b[column] -= l.rows[l.at(row, column)] * b[row];
            }
        }
        b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_a_small_system() {
        // [4 1 0; 1 3 1; 0 1 2] x = [6 10 8], so x = [1 2 3].
        let mut matrix = Banded::new(3, 1);
        for (row, column, value) in [
            (0, 0, 4.0),
            (1, 0, 1.0),
            (1, 1, 3.0),
            (2, 1, 1.0),
            (2, 2, 2.0),
        ] {
            matrix.add(row, column, value);
        }
        let x = matrix.factorise().unwrap().solve(vec![6.0, 10.0, 8.0]);
        for (x, expected) in x.iter().zip([1.0, 2.0, 3.0]) {
            assert!((x - expected).abs() < 1e-12);
        }
    }

    #[test]
    fn a_singular_matrix_is_reported() {
        let mut matrix = Banded::new(2, 1);
        for (row, column) in [(0, 0), (1, 0), (1, 1)] {
            matrix.add(row, column, 1.0);
        }
        assert_eq!(matrix.factorise().err(), Some(Singular(1)));
    }
}
