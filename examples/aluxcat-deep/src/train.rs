//! `trainNTimes`: gradient descent on the summed squared error, gradients from reverse mode.

use crate::net::{ErrSqrCat as _, Params};
use aluxcat_ad::{Ad, Dual, chase_l};
use aluxcat_fn::{Additive as _, FnCat};

/// The summed squared error of `p` over `samples`, and its gradient.
pub fn loss(p: &Params, samples: &[([f64; 2], f64)]) -> (f64, Params) {
    let err = Ad(Dual(FnCat)).err_sqr();
    let zero = <Params as aluxcat_fn::Additive>::zero();
    samples.iter().fold((0.0, zero), |(sum, gradient), &(x, y)| {
        let (e, back) = err.at((*p, (x, y)));
        (sum + e, gradient.plus(back.call(1.0).0))
    })
}

/// The parameters after each of `steps` steps at `rate` from `start`, `start` first.
pub fn train(start: Params, samples: &[([f64; 2], f64)], rate: f64, steps: usize) -> Vec<Params> {
    chase_l(-rate, |p| loss(p, samples).1, start, steps)
}
