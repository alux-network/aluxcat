//! Minimization by gradient descent, concat's `GradientDescent`: a step moves along the gradient a
//! reverse-mode derivative answers, until the steps stop changing the point.

use crate::Diff;
use alux_ext::ext;
use aluxcat_fn::{Additive, Function};

/// A value scaled by a number: the other half, with [`Additive`], of a vector space.
pub trait Scaled {
    /// `s *^ self`.
    #[must_use]
    fn scaled(self, s: f64) -> Self;
}

impl Scaled for f64 {
    fn scaled(self, s: f64) -> Self {
        s * self
    }
}

impl Scaled for () {
    fn scaled(self, _: f64) -> Self {}
}

impl<A, B> Scaled for (A, B)
where
    A: Scaled,
    B: Scaled,
{
    fn scaled(self, s: f64) -> Self {
        (self.0.scaled(s), self.1.scaled(s))
    }
}

impl<A, const N: usize> Scaled for [A; N]
where
    A: Scaled,
{
    fn scaled(self, s: f64) -> Self {
        self.map(|a| a.scaled(s))
    }
}

/// `fixN` bounded: applies `next` from `a` until a step changes nothing or `limit` steps are taken,
/// answering the point and the steps taken.
pub fn fix_n<A>(next: impl Fn(&A) -> A, mut a: A, limit: usize) -> (A, usize)
where
    A: PartialEq,
{
    for n in 0..limit {
        let after = next(&a);
        if after == a {
            return (a, n);
        }
        a = after;
    }
    (a, limit)
}

/// `chaseN`: moves from `a` by `gamma` times what `direction` answers there, to a fixed point.
pub fn chase_n<A>(gamma: f64, direction: impl Fn(&A) -> A, a: A, limit: usize) -> (A, usize)
where
    A: Additive + Scaled + PartialEq + Clone,
{
    fix_n(|a| a.clone().plus(direction(a).scaled(gamma)), a, limit)
}

/// `chaseL`: the points a chase passes through, `steps` of them after `a`.
pub fn chase_l<A>(gamma: f64, direction: impl Fn(&A) -> A, a: A, steps: usize) -> Vec<A>
where
    A: Additive + Scaled + Clone,
{
    let mut trace = Vec::with_capacity(steps + 1);
    let mut at = a;
    for _ in 0..steps {
        let moved = at.clone().plus(direction(&at).scaled(gamma));
        trace.push(at);
        at = moved;
    }
    trace.push(at);
    trace
}

/// Gradient descent on a function differentiated in reverse mode.
#[ext(name = DescentExt)]
pub impl<A> Diff<A, f64, Function<f64, A>>
where
    A: Additive + Scaled + PartialEq + Clone + 'static,
{
    /// `gradientD`: the gradient at `a`, the derivative's transpose of the sensitivity `1`.
    fn gradient(&self, a: &A) -> A {
        self.derivative(a.clone()).call(1.0)
    }

    /// `maximizeN`: ascends from `a` at rate `gamma`, answering the point it stops at and the steps.
    fn maximize_n(&self, gamma: f64, a: A, limit: usize) -> (A, usize) {
        chase_n(gamma, |a| self.gradient(a), a, limit)
    }

    /// `minimizeN`: descends from `a` at rate `gamma`, answering the point it stops at and the steps.
    fn minimize_n(&self, gamma: f64, a: A, limit: usize) -> (A, usize) {
        chase_n(-gamma, |a| self.gradient(a), a, limit)
    }

    /// `minimize`: the point a descent from `a` stops at.
    fn minimize(&self, gamma: f64, a: A, limit: usize) -> A {
        self.minimize_n(gamma, a, limit).0
    }

    /// `maximize`: the point an ascent from `a` stops at.
    fn maximize(&self, gamma: f64, a: A, limit: usize) -> A {
        self.maximize_n(gamma, a, limit).0
    }

    /// `minimizeL`: the points of a descent from `a`, `steps` of them after it.
    fn minimize_l(&self, gamma: f64, a: A, steps: usize) -> Vec<A> {
        chase_l(-gamma, |a| self.gradient(a), a, steps)
    }
}
