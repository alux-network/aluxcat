//! Two readings of the same observations `(uᵢ, bᵢ)`, directions as the rows of `U` and slopes as `b`:
//! the average `Uᵀb / m`, and the minimum-norm minimizer of `‖Uz − b‖₂`.

use crate::probe::{DIM, Observation, Vector};

/// A decoder: a nonempty collection of observations to a parameter sensitivity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decoding {
    /// [`average`].
    Average,
    /// [`least_squares`].
    LeastSquares,
}

/// A decoded sensitivity, with the rank and condition of the design when the decoder reads them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Decoded {
    /// The estimate `ĝ`.
    pub estimate: Vector,
    /// The numerical rank of the design, for least squares.
    pub rank: Option<usize>,
    /// Its condition number when of full column rank, for least squares.
    pub condition: Option<f64>,
}

impl Decoding {
    /// The sensitivity this decoder reads from `observations`, undefined (`None`) when there are none.
    pub fn decode(self, observations: &[Observation]) -> Option<Decoded> {
        if observations.is_empty() {
            return None;
        }
        Some(match self {
            Decoding::Average => Decoded { estimate: average(observations), rank: None, condition: None },
            Decoding::LeastSquares => {
                let fit = least_squares(observations);
                Decoded { estimate: fit.estimate, rank: Some(fit.rank), condition: fit.condition }
            }
        })
    }

    /// Its name in the output.
    pub fn name(self) -> &'static str {
        match self {
            Decoding::Average => "average",
            Decoding::LeastSquares => "least_squares",
        }
    }
}

/// A least-squares estimate and the design it was read from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeastSquares {
    /// The minimum-norm minimizer of `‖Uz − b‖₂`.
    pub estimate: Vector,
    /// The numerical rank of `U`: singular values above `ε · max(m, n) · σ_max`.
    pub rank: usize,
    /// `σ_max / σ_min` when `U` has full column rank, else `None`: the observations leave the null
    /// space undetermined and the estimate takes no component there.
    pub condition: Option<f64>,
}

/// `Uᵀb / m`: the original estimator, unbiased for sign directions because `E[uuᵀ] = I`.
pub fn average(observations: &[Observation]) -> Vector {
    let m: f64 = observations.iter().map(|_| 1.0).sum();
    let mut sum = [0.0; DIM];
    for o in observations {
        sum.iter_mut().zip(&o.direction).for_each(|(acc, u)| *acc += o.slope * u);
    }
    sum.map(|acc| acc / m)
}

/// The minimum-norm least-squares solution through the singular value decomposition of `U`, by one-sided
/// Jacobi rotations of its columns, which also serves underdetermined and rank-deficient designs.
pub fn least_squares(observations: &[Observation]) -> LeastSquares {
    let rows: f64 = observations.iter().map(|_| 1.0).sum();
    // Columns of `U V`, rotated until orthogonal; `V` accumulates the rotations.
    let mut w: Vec<Vec<f64>> = (0..DIM).map(|j| observations.iter().map(|o| o.direction[j]).collect()).collect();
    let mut v: [Vector; DIM] = std::array::from_fn(|j| std::array::from_fn(|i| if i == j { 1.0 } else { 0.0 }));
    for _sweep in 0..60 {
        let mut rotated = false;
        for j in 0..DIM {
            for k in j + 1..DIM {
                let (a, b, c) = (dot(&w[j], &w[j]), dot(&w[k], &w[k]), dot(&w[j], &w[k]));
                if c.abs() <= f64::EPSILON * (a * b).sqrt() {
                    continue;
                }
                rotated = true;
                let zeta = (b - a) / (2.0 * c);
                let t = zeta.signum() / (zeta.abs() + zeta.mul_add(zeta, 1.0).sqrt());
                let cs = 1.0 / t.mul_add(t, 1.0).sqrt();
                let sn = cs * t;
                let (left, right) = w.split_at_mut(k);
                for (x, y) in left[j].iter_mut().zip(&mut right[0]) {
                    (*x, *y) = (cs * *x - sn * *y, sn * *x + cs * *y);
                }
                for row in &mut v {
                    let (x, y) = (row[j], row[k]);
                    row[j] = cs * x - sn * y;
                    row[k] = sn * x + cs * y;
                }
            }
        }
        if !rotated {
            break;
        }
    }
    let sigma: Vec<f64> = w.iter().map(|col| dot(col, col).sqrt()).collect();
    let largest = sigma.iter().fold(0.0_f64, |a, s| a.max(*s));
    let cutoff = f64::EPSILON * rows.max(f64::from(u8::try_from(DIM).unwrap_or(u8::MAX))) * largest;
    let kept: Vec<usize> = (0..DIM).filter(|&j| sigma[j] > cutoff).collect();
    let b: Vec<f64> = observations.iter().map(|o| o.slope).collect();
    // z = Σⱼ vⱼ (wⱼ · b) / σⱼ², over the kept singular values.
    let mut estimate = [0.0; DIM];
    for &j in &kept {
        let coefficient = dot(&w[j], &b) / (sigma[j] * sigma[j]);
        estimate.iter_mut().zip(&v).for_each(|(z, row)| *z += coefficient * row[j]);
    }
    let smallest = kept.iter().map(|&j| sigma[j]).fold(f64::INFINITY, f64::min);
    LeastSquares { estimate, rank: kept.len(), condition: (kept.len() == DIM).then(|| largest / smallest) }
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

#[cfg(test)]
mod tests {
    use super::{Decoding, average, least_squares};
    use crate::probe::{DIM, Observation, SplitMix64, Vector};

    const G: Vector = [3.0, -1.0, 0.5, 2.0, -4.0, 0.25, 1.0, -2.0, 0.0, 6.0, -0.5, 1.5, -3.0];

    fn exact(direction: Vector) -> Observation {
        Observation { direction, slope: direction.iter().zip(&G).map(|(u, g)| u * g).sum() }
    }

    fn unit(i: usize) -> Vector {
        std::array::from_fn(|j| if i == j { 1.0 } else { 0.0 })
    }

    fn close(a: &Vector, b: &Vector, tolerance: f64) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() <= tolerance)
    }

    #[test]
    fn exact_slopes_on_a_full_rank_sign_design_give_the_gradient() {
        let mut rng = SplitMix64(3);
        let seen: Vec<Observation> = (0..32).map(|_| exact(rng.signs())).collect();
        let fit = least_squares(&seen);
        assert_eq!(fit.rank, DIM);
        assert!(fit.condition.is_some_and(f64::is_finite));
        assert!(close(&fit.estimate, &G, 1e-12), "{fit:?}");
    }

    #[test]
    fn a_deficient_design_takes_no_component_in_its_null_space() {
        // Twelve coordinates and a repeat of the first: rank 12, and the last coordinate unseen.
        let seen: Vec<Observation> = (0..12).map(unit).chain([unit(0)]).map(exact).collect();
        let fit = least_squares(&seen);
        assert_eq!((fit.rank, fit.condition), (12, None));
        let want: Vector = std::array::from_fn(|i| if i < 12 { G[i] } else { 0.0 });
        assert!(close(&fit.estimate, &want, 1e-12), "{fit:?}");
    }

    #[test]
    fn an_underdetermined_design_answers_the_minimum_norm_solution() {
        let seen = [exact([1.0; DIM])];
        let fit = least_squares(&seen);
        let slope = seen[0].slope;
        assert_eq!(fit.rank, 1);
        assert!(close(&fit.estimate, &[slope / 13.0; DIM], 1e-12), "{fit:?}");
    }

    #[test]
    fn no_observations_decode_to_nothing() {
        assert_eq!(Decoding::Average.decode(&[]), None);
        assert_eq!(Decoding::LeastSquares.decode(&[]), None);
    }

    #[test]
    fn averaging_coordinates_scales_the_gradient_by_their_count() {
        let seen: Vec<Observation> = (0..DIM).map(unit).map(exact).collect();
        assert!(close(&average(&seen), &G.map(|g| g / 13.0), 1e-12));
    }
}
