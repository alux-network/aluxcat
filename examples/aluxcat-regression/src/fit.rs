//! Gradient descent on the model's squared error, with gradients from reverse-mode differentiation.

use crate::model::{Line, SqErrCat as _};
use aluxcat_ad::{Ad, Dual, chase_l};
use aluxcat_fn::{Additive as _, FnCat};

/// Where a descent is at one step: the line, and its total squared error over the points.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// The line at this step.
    pub line: Line,
    /// Its total squared error over the points.
    pub loss: f64,
}

/// Descends from the line `y = 0` at `rate` for `steps` steps, answering each step.
pub fn descend(points: &[(f64, f64)], rate: f64, steps: usize) -> Vec<Step> {
    let loss = Ad(Dual(FnCat)).sq_err();
    let total = |line: &Line| {
        points.iter().fold((0.0, Line::default()), |(sum, gradient), &(x, y)| {
            let (err, back) = loss.at((*line, (x, y)));
            (sum + err, gradient.plus(back.call(1.0).0))
        })
    };
    let trace = chase_l(-rate, |line| total(line).1, Line::default(), steps.saturating_sub(1));
    trace.into_iter().map(|line| Step { line, loss: total(&line).0 }).collect()
}

#[cfg(test)]
mod tests {
    use super::descend;

    #[test]
    fn descent_finds_the_line_the_points_lie_on() {
        let points = [(-2.0, -3.0), (-1.0, -1.0), (0.0, 1.0), (1.0, 3.0), (3.0, 7.0)];
        let last = *descend(&points, 0.02, 100).last().expect("a step");
        assert!((last.line.w - 2.0).abs() < 1e-6 && (last.line.b - 1.0).abs() < 1e-6, "ended at {last:?}");
        assert!(last.loss < 1e-9);
    }
}
