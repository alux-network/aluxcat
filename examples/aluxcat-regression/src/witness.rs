//! The loss is 1. Which way should the bias move? Two hidden targets give the same loss and
//! opposite derivatives, so no rule from the loss alone can answer; two more value queries can.

use crate::model::{Line, SqErrCat as _};
use aluxcat_ad::{Ad, Dual};
use aluxcat_category::Denote as _;
use aluxcat_fn::FnCat;

/// What a learner can and cannot tell about one hidden target, at one bias.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Witness {
    /// The target, known to the experimenter and hidden from the learner.
    pub target: f64,
    /// The loss at the bias.
    pub center: f64,
    /// The loss one probe radius to the left.
    pub left: f64,
    /// The loss one probe radius to the right.
    pub right: f64,
    /// The bias derivative from the probes: right minus left over twice the radius.
    pub probed: f64,
    /// The bias derivative from reverse-mode differentiation of the same `sq_err`.
    pub derived: f64,
}

/// The only access a learner has to the target: `sq_err` read in `FnCat`, for the line with weight 0 at
/// input 0, as a function of its bias. For this family `(L(b + h) − L(b − h)) / 2h = 2(b − t)` exactly.
pub fn oracle(target: f64) -> impl Fn(f64) -> f64 {
    let err = FnCat.sq_err();
    move |b| FnCat.denote(&err, (Line { w: 0.0, b }, (0.0, target)))
}

/// Queries the oracle for `target` at `bias` and a probe radius `h` to either side, and reads the bias
/// derivative from the same `sq_err` in `Ad<Dual<FnCat>>`.
pub fn witness(target: f64, bias: f64, h: f64) -> Witness {
    let loss = oracle(target);
    let (_, back) = Ad(Dual(FnCat)).sq_err().at((Line { w: 0.0, b: bias }, (0.0, target)));
    let (center, left, right) = (loss(bias), loss(bias - h), loss(bias + h));
    Witness { target, center, left, right, probed: (right - left) / (2.0 * h), derived: back.call(1.0).0.b }
}

#[cfg(test)]
mod tests {
    use super::{Witness, witness};

    #[test]
    fn same_loss_opposite_derivatives() {
        let rows = [witness(1.0, 0.0, 0.25), witness(-1.0, 0.0, 0.25)];
        let want = [
            Witness { target: 1.0, center: 1.0, left: 1.5625, right: 0.5625, probed: -2.0, derived: -2.0 },
            Witness { target: -1.0, center: 1.0, left: 0.5625, right: 1.5625, probed: 2.0, derived: 2.0 },
        ];
        assert_eq!(rows, want);
    }

    #[test]
    fn probes_give_the_slope_at_any_radius_and_target() {
        for (t, b, h) in [(0.3, -1.25, 1e-3), (-4.0, 2.0, 3.0), (7.5, 0.5, 0.125)] {
            let w = witness(t, b, h);
            assert!((w.probed - w.derived).abs() < 1e-9 * (1.0 + w.derived.abs()), "{w:?}");
        }
    }
}
