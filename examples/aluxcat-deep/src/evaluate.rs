//! The evaluator's view of one step: the exact gradient `g` at the pre-update point, against the
//! learner's estimate `ĝ` and the displacement `Δp` it applied. None of it reaches the learner.

use crate::net::Params;
use crate::probe::{Vector, cosine, dot, norm, unflatten};
use aluxcat_fn::Additive as _;

/// The parameter update `(p, Δp) ↦ p + Δp`, by the parameters' own addition.
pub fn displace(p: &Params, displacement: &Vector) -> Params {
    p.plus(unflatten(displacement))
}

/// How an estimate and a displacement relate to the exact gradient. Cosines and ratios are `None`
/// where a norm they divide by is zero: undefined, never 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Diagnostics {
    /// `‖g‖`.
    pub gradient_norm: f64,
    /// `‖ĝ‖`.
    pub estimate_norm: f64,
    /// `‖Δp‖`.
    pub displacement_norm: f64,
    /// `cos(ĝ, g)`.
    pub estimate_cosine: Option<f64>,
    /// `‖ĝ‖ / ‖g‖`.
    pub estimate_ratio: Option<f64>,
    /// `cos(Δp, −g)`.
    pub displacement_cosine: Option<f64>,
    /// `‖Δp‖ / ‖g‖`.
    pub displacement_ratio: Option<f64>,
    /// `⟨g, Δp⟩`: negative is a local descent direction, not a promise that the loss falls.
    pub directional: f64,
}

/// The diagnostics of `estimate` and `displacement` against the exact gradient `g`.
pub fn diagnose(g: &Vector, estimate: &Vector, displacement: &Vector) -> Diagnostics {
    let gradient_norm = norm(g);
    let ratio = |n: f64| (gradient_norm > 0.0).then(|| n / gradient_norm);
    let (estimate_norm, displacement_norm) = (norm(estimate), norm(displacement));
    Diagnostics {
        gradient_norm,
        estimate_norm,
        displacement_norm,
        estimate_cosine: cosine(estimate, g),
        estimate_ratio: ratio(estimate_norm),
        displacement_cosine: cosine(displacement, &g.map(|x| -x)),
        displacement_ratio: ratio(displacement_norm),
        directional: dot(g, displacement),
    }
}

#[cfg(test)]
mod tests {
    use super::{diagnose, displace};
    use crate::START;
    use crate::probe::{DIM, Vector, flatten, unflatten};
    use aluxcat_ad::Scaled as _;
    use aluxcat_fn::Additive as _;

    fn same(a: &Vector, b: &Vector) -> bool {
        a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
    }

    #[test]
    fn flattening_preserves_addition_and_scaling() {
        let d: Vector = std::array::from_fn(|i| f64::from(u8::try_from(i).expect("small")) * 0.25 - 1.0);
        let sum = START.plus(unflatten(&d));
        let flat: Vector = std::array::from_fn(|i| flatten(&START)[i] + d[i]);
        assert!(same(&flatten(&sum), &flat));
        assert!(same(&flatten(&displace(&START, &d)), &flat));
        assert!(same(&flatten(&START.scaled(-0.5)), &flatten(&START).map(|x| -0.5 * x)));
    }

    #[test]
    fn zero_vectors_leave_cosines_and_ratios_undefined() {
        let zero = [0.0; DIM];
        let one = [1.0; DIM];
        let at_zero_gradient = diagnose(&zero, &one, &one);
        assert_eq!(
            (at_zero_gradient.estimate_cosine, at_zero_gradient.estimate_ratio, at_zero_gradient.displacement_ratio),
            (None, None, None)
        );
        let still = diagnose(&one, &zero, &zero);
        assert_eq!((still.estimate_cosine, still.displacement_cosine), (None, None));
        assert_eq!((still.estimate_ratio, still.displacement_ratio), (Some(0.0), Some(0.0)));
    }
}
