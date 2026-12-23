//! Nelder-Mead: finds a low point of a smooth function of a few numbers, without its slope.

/// Stops after `rounds`, or once the simplex's corners differ by less than `close`.
pub fn minimise(
    start: &[f64],
    step: f64,
    rounds: usize,
    close: f64,
    of: impl Fn(&[f64]) -> f64,
) -> (Vec<f64>, f64) {
    let size = start.len();
    let scored = |x: Vec<f64>| {
        let value = of(&x);
        (x, if value.is_nan() { f64::INFINITY } else { value })
    };
    let mut simplex = vec![scored(start.to_vec())];
    for axis in 0..size {
        let mut corner = start.to_vec();
        corner[axis] += step;
        simplex.push(scored(corner));
    }
    for _ in 0..rounds {
        simplex.sort_by(|a, b| a.1.total_cmp(&b.1));
        if simplex[size].1 - simplex[0].1 < close {
            break;
        }
        let centre: Vec<f64> = (0..size)
            .map(|axis| simplex[..size].iter().map(|(x, _)| x[axis]).sum::<f64>() / size as f64)
            .collect();
        // From the worst corner through the centre of the others: 1 is its reflection.
        let along = |by: f64| {
            let worst = &simplex[size].0;
            scored(
                centre
                    .iter()
                    .zip(worst)
                    .map(|(c, w)| c + by * (c - w))
                    .collect(),
            )
        };
        let reflected = along(1.0);
        let next = if reflected.1 < simplex[0].1 {
            let further = along(2.0);
            if further.1 < reflected.1 {
                further
            } else {
                reflected
            }
        } else if reflected.1 < simplex[size - 1].1 {
            reflected
        } else {
            along(if reflected.1 < simplex[size].1 {
                0.5
            } else {
                -0.5
            })
        };
        if next.1 < simplex[size].1 {
            simplex[size] = next;
        } else {
            let best = simplex[0].0.clone();
            for corner in &mut simplex[1..] {
                *corner = scored(
                    corner
                        .0
                        .iter()
                        .zip(&best)
                        .map(|(x, b)| (x + b) / 2.0)
                        .collect(),
                );
            }
        }
    }
    simplex
        .into_iter()
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .expect("a simplex has corners")
}

#[cfg(test)]
mod tests {
    #[test]
    fn finds_the_bottom_of_a_curved_valley() {
        let rosenbrock = |x: &[f64]| (1.0 - x[0]).powi(2) + 100.0 * (x[1] - x[0] * x[0]).powi(2);
        let (x, _) = super::minimise(&[-1.2, 1.0], 0.5, 500, 1e-9, rosenbrock);
        assert!(
            (x[0] - 1.0).abs() < 1e-2 && (x[1] - 1.0).abs() < 1e-2,
            "{x:?}"
        );
    }
}
