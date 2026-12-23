//! Writes fitted surfaces as JSON, one per line, for `scripts/check_gaussian.py` to compare with
//! scikit-learn's.

use next_guess::{Gaussian, Rng};

fn main() {
    let mut rng = Rng::new(7);
    for (count, size) in [(6, 1), (15, 2), (40, 3), (60, 6)] {
        let mut points = |count: usize| -> Vec<Vec<f64>> {
            (0..count)
                .map(|_| (0..size).map(|_| rng.unit()).collect())
                .collect()
        };
        let (tests, asked) = (points(count), points(20));
        let values: Vec<f64> = tests
            .iter()
            .map(|p| {
                p.iter()
                    .enumerate()
                    .map(|(k, x)| (4.0 * x + k as f64).sin())
                    .sum()
            })
            .collect();
        let surface = Gaussian::fit(&tests, &values, None).expect("distinct tests");
        let (heights, doubts): (Vec<f64>, Vec<f64>) = asked.iter().map(|p| surface.at(p)).unzip();
        println!(
            "{{\"tests\":{tests:?},\"values\":{values:?},\"lengths\":{:?},\"bumps\":{:?},\"asked\":{asked:?},\"heights\":{heights:?},\"doubts\":{doubts:?},\"logLikelihood\":{:?}}}",
            surface.settings().lengths,
            surface.settings().bumps,
            surface.log_likelihood(),
        );
    }
}
