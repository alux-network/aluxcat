//! Function values. In forward mode a function object is a differentiable function, and its tangent
//! is the function of the changes of its values, point by point. In reverse mode its cotangent is the
//! sensitivities sent back at the points it was applied.

use crate::{Ad, Diff, Dual};
use aluxcat_category::{Apply, Closed, Curry};
use aluxcat_fn::{Additive, FnCat, Function};

impl Closed for Ad<FnCat> {
    type Exp<A, B> = Diff<A, B, Function<A, B>>;
}

impl Closed for Ad<Dual<FnCat>> {
    type Exp<A, B> = Applied<A, B>;
}

/// A function value in reverse mode: the differentiable function, its derivative a transpose, and the
/// sensitivities sent back to it, each an output's sensitivity at the point it was applied. A value
/// holds the function and no sensitivities; a cotangent holds sensitivities, and sums them.
pub struct Applied<A, B> {
    /// The function, which a cotangent does not hold.
    pub function: Option<Diff<A, B, Function<B, A>>>,
    /// Each point the function was applied at, with the sensitivity of its output there.
    pub sensitivities: Vec<(A, B)>,
}

impl<A, B> Applied<A, B> {
    /// The function value.
    pub fn new(function: Diff<A, B, Function<B, A>>) -> Self {
        Self { function: Some(function), sensitivities: Vec::new() }
    }
}

impl<A, B> Clone for Applied<A, B>
where
    A: Clone,
    B: Clone,
{
    fn clone(&self) -> Self {
        Self { function: self.function.clone(), sensitivities: self.sensitivities.clone() }
    }
}

impl<A, B> Additive for Applied<A, B> {
    fn zero() -> Self {
        Self { function: None, sensitivities: Vec::new() }
    }

    fn is_zero(&self) -> bool {
        self.sensitivities.is_empty()
    }

    /// The sensitivities of both, the formal sum.
    fn plus(mut self, other: Self) -> Self {
        self.function = self.function.or(other.function);
        self.sensitivities.extend(other.sensitivities);
        self
    }
}

/// `apply` at `(f, a)` sends a sensitivity `db` back to `f` at `a`, and to `a` through `f`'s transposed
/// derivative there.
impl<A, B> Apply<A, B> for Ad<Dual<FnCat>>
where
    A: Clone + 'static,
    B: Clone + 'static,
{
    fn apply(&self) -> Diff<(Applied<A, B>, A), B, Function<B, (Applied<A, B>, A)>> {
        Diff::new(|(f, a): (Applied<A, B>, A)| {
            let function = f.function.expect("a function value holds its function");
            let (b, transpose) = function.at(a.clone());
            let back = Function::new(move |db: B| {
                let sent = Applied { function: None, sensitivities: vec![(a.clone(), db.clone())] };
                (sent, transpose.call(db))
            });
            (b, back)
        })
    }
}

/// `curry f` at `a` is `f` beside `a`, differentiated in `b` alone. The sensitivities sent back to it
/// reach `a` through `f`'s transposed derivative at each point it was applied, summed.
impl<A, B, C> Curry<A, B, C> for Ad<Dual<FnCat>>
where
    A: Additive + Clone + 'static,
    B: Clone + 'static,
    C: 'static,
{
    fn curry(&self, f: Diff<(A, B), C, Function<C, (A, B)>>) -> Diff<A, Applied<B, C>, Function<Applied<B, C>, A>> {
        Diff::new(move |a: A| {
            let (g, at) = (f.clone(), a.clone());
            let beside = Diff::new(move |b: B| {
                let (c, transpose) = g.at((at.clone(), b));
                (c, Function::new(move |dc| transpose.call(dc).1))
            });
            let f = f.clone();
            let back = Function::new(move |sent: Applied<B, C>| {
                sent.sensitivities
                    .into_iter()
                    .fold(A::zero(), |sum, (b, dc)| sum.plus(f.derivative((a.clone(), b)).call(dc).0))
            });
            (Applied::new(beside), back)
        })
    }
}

/// Tangents of a function value add point by point. A tangent is read only for its values, so its
/// own derivative is zero.
impl<A, B> Additive for Diff<A, B, Function<A, B>>
where
    A: Clone + 'static,
    B: Additive + Clone + 'static,
{
    fn zero() -> Self {
        Diff::new(|_| (B::zero(), Function::new(|_| B::zero())))
    }

    /// A function's tangent is not known to be zero without trying every point.
    fn is_zero(&self) -> bool {
        false
    }

    fn plus(self, other: Self) -> Self {
        Diff::new(move |a: A| {
            let (left, right) = (self.at(a.clone()).0, other.at(a).0);
            (left.plus(right), Function::new(|_| B::zero()))
        })
    }
}

/// `apply` at `(f, a)` changes by the change of `f` at `a`, plus `f`'s derivative at `a` of the change
/// of `a`.
impl<A, B> Apply<A, B> for Ad<FnCat>
where
    A: Clone + 'static,
    B: Additive + Clone + 'static,
{
    fn apply(&self) -> Diff<(Diff<A, B, Function<A, B>>, A), B, Function<(Diff<A, B, Function<A, B>>, A), B>> {
        Diff::new(|(f, a): (Diff<A, B, Function<A, B>>, A)| {
            let (b, df) = f.at(a.clone());
            (b, Function::new(move |(dfn, da): (Diff<A, B, Function<A, B>>, A)| dfn.at(a.clone()).0.plus(df.call(da))))
        })
    }
}

/// `curry f` at `a` is `f` beside `a`, differentiated in `b` alone; it changes, for a change of `a`,
/// by `f`'s derivative in `a` alone, at every `b`.
impl<A, B, C> Curry<A, B, C> for Ad<FnCat>
where
    A: Additive + Clone + 'static,
    B: Additive + Clone + 'static,
    C: Additive + 'static,
{
    fn curry(
        &self,
        f: Diff<(A, B), C, Function<(A, B), C>>,
    ) -> Diff<A, Diff<B, C, Function<B, C>>, Function<A, Diff<B, C, Function<B, C>>>> {
        Diff::new(move |a: A| {
            let (g, at) = (f.clone(), a.clone());
            let beside = Diff::new(move |b: B| {
                let (c, d) = g.at((at.clone(), b));
                (c, Function::new(move |db| d.call((A::zero(), db))))
            });
            let f = f.clone();
            let change = Function::new(move |da: A| {
                let (f, a) = (f.clone(), a.clone());
                Diff::new(move |b: B| {
                    let d = f.derivative((a.clone(), b));
                    (d.call((da.clone(), B::zero())), Function::new(|_| C::zero()))
                })
            });
            (beside, change)
        })
    }
}
