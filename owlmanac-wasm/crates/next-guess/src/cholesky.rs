//! The Cholesky factor of a small dense matrix, for the Gaussian process.

pub struct Cholesky {
    size: usize,
    /// Row by row, the lower half: row `i` starts at `i (i + 1) / 2`.
    rows: Vec<f64>,
}

impl Cholesky {
    /// Factorises the symmetric matrix whose lower half is `at(row, column)`. None if it isn't
    /// positive definite.
    pub fn new(size: usize, at: impl Fn(usize, usize) -> f64) -> Option<Self> {
        let mut rows: Vec<f64> = Vec::with_capacity(size * (size + 1) / 2);
        for row in 0..size {
            let start = rows.len();
            for column in 0..=row {
                let other = column * (column + 1) / 2;
                let sum = dot(&rows[start..start + column], &rows[other..other + column]);
                let left = at(row, column) - sum;
                if column < row {
                    rows.push(left / rows[other + column]);
                } else if left > 0.0 {
                    rows.push(left.sqrt());
                } else {
                    return None;
                }
            }
        }
        Some(Self { size, rows })
    }

    fn row(&self, row: usize) -> &[f64] {
        let start = row * (row + 1) / 2;
        &self.rows[start..=start + row]
    }

    /// L x. With independent random numbers for `x`, that's a random draw with this covariance.
    pub fn times(&self, x: &[f64]) -> Vec<f64> {
        (0..self.size)
            .map(|row| dot(self.row(row), &x[..=row]))
            .collect()
    }

    /// Solves L x = b, the first half of a solve.
    pub fn half_solve(&self, mut b: Vec<f64>) -> Vec<f64> {
        for row in 0..self.size {
            let l = self.row(row);
            let sum = dot(&l[..row], &b[..row]);
            b[row] = (b[row] - sum) / l[row];
        }
        b
    }

    pub fn solve(&self, b: Vec<f64>) -> Vec<f64> {
        let mut x = self.half_solve(b);
        for row in (0..self.size).rev() {
            let l = self.row(row);
            x[row] /= l[row];
            let solved = x[row];
            for (x, l) in x.iter_mut().zip(&l[..row]) {
                *x -= l * solved;
            }
        }
        x
    }

    pub fn log_determinant(&self) -> f64 {
        (0..self.size)
            .map(|row| 2.0 * self.row(row)[row].ln())
            .sum()
    }
}

/// Summing in lanes lets the compiler use SIMD, which it can't for a plain sum, as that would change
/// the order of the additions.
pub fn dot(a: &[f64], b: &[f64]) -> f64 {
    const LANES: usize = 4;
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
