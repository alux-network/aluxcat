use crate::{Bounded, BoundsFn, Iv};
use alux_shape::Sum2;
use aluxcat_category::{
    Apply, Cartesian, Category, Closed, Cocartesian, Compose, Constant, Curry, Distl, Distr, Exl, Exr, Fork, Identity,
    Inl, Inr, It, Join, Terminal,
};
use core::fmt::{self, Debug, Formatter};
use core::marker::PhantomData;
use std::rc::Rc;

/// The category of interval analysis: a morphism answers what its output can be, given what its
/// input can be. Every value the function a morphism means answers for an input within the bounds
/// lies within the bounds it answers.
#[derive(Clone, Copy, Debug, Default)]
pub struct IntervalCat;

/// An interval analysis from `A` to `B`: the morphism of [`IntervalCat`].
pub struct Interval<A, B> {
    pub(crate) bounds: Rc<dyn Fn(Iv) -> Iv>,
    objects: PhantomData<fn(A) -> B>,
}

impl<A, B> Interval<A, B> {
    /// States an analysis by the bounds it answers for each input's.
    pub fn new(bounds: impl Fn(Iv) -> Iv + 'static) -> Self {
        Self { bounds: Rc::new(bounds), objects: PhantomData }
    }

    /// What the output can be when the input is within `input`.
    pub fn bounds(&self, input: Iv) -> Iv {
        (self.bounds)(input)
    }
}

impl<A, B> Clone for Interval<A, B> {
    fn clone(&self) -> Self {
        Self { bounds: self.bounds.clone(), objects: PhantomData }
    }
}

impl<A, B> Debug for Interval<A, B> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("interval")
    }
}

impl Category for IntervalCat {
    type Hom<A, B> = Interval<A, B>;
}

impl Cartesian for IntervalCat {
    type Prod<A, B> = (A, B);
}

impl Cocartesian for IntervalCat {
    type Coprod<A, B> = Sum2<A, B>;
}

impl Closed for IntervalCat {
    type Exp<A, B> = Interval<A, B>;
}

impl Terminal for IntervalCat {
    type Unit = ();
}

fn pair(bounds: Iv) -> (Iv, Iv) {
    match bounds {
        Iv::Pair(a, b) => (*a, *b),
        other => unreachable!("a product is bounded by a pair, not {other:?}"),
    }
}

impl<A> Identity<A> for IntervalCat {
    fn id(&self) -> Interval<A, A> {
        Interval::new(|bounds| bounds)
    }
}

impl<A, B, C> Compose<A, B, C> for IntervalCat {
    fn compose(&self, g: Interval<B, C>, f: Interval<A, B>) -> Interval<A, C> {
        let (f, g) = (f.bounds, g.bounds);
        Interval::new(move |bounds| g(f(bounds)))
    }
}

impl<A, B> Exl<A, B> for IntervalCat {
    fn exl(&self) -> Interval<(A, B), A> {
        Interval::new(|bounds| pair(bounds).0)
    }
}

impl<A, B> Exr<A, B> for IntervalCat {
    fn exr(&self) -> Interval<(A, B), B> {
        Interval::new(|bounds| pair(bounds).1)
    }
}

impl<A, C, D> Fork<A, C, D> for IntervalCat {
    /// Each component's bounds, separately: a fork forgets how its components relate.
    fn fork(&self, f: Interval<A, C>, g: Interval<A, D>) -> Interval<A, (C, D)> {
        let (f, g) = (f.bounds, g.bounds);
        Interval::new(move |bounds: Iv| Iv::pair(f(bounds.clone()), g(bounds)))
    }
}

impl<A> It<A> for IntervalCat {
    fn it(&self) -> Interval<A, ()> {
        Interval::new(|_| Iv::Unit)
    }
}

impl<A, B> Constant<A, B> for IntervalCat
where
    B: Bounded,
{
    fn constant(&self, b: B) -> Interval<A, B> {
        let point = b.point();
        Interval::new(move |_| point.clone())
    }
}

impl<A, B> Inl<A, B> for IntervalCat {
    fn inl(&self) -> Interval<A, Sum2<A, B>> {
        Interval::new(|bounds| Iv::Sum(Some(Box::new(bounds)), None))
    }
}

impl<A, B> Inr<A, B> for IntervalCat {
    fn inr(&self) -> Interval<B, Sum2<A, B>> {
        Interval::new(|bounds| Iv::Sum(None, Some(Box::new(bounds))))
    }
}

impl<A, B, C> Join<A, B, C> for IntervalCat {
    /// The hull of the branches the input may take.
    fn join(&self, f: Interval<A, C>, g: Interval<B, C>) -> Interval<Sum2<A, B>, C> {
        let (f, g) = (f.bounds, g.bounds);
        Interval::new(move |bounds| match bounds {
            Iv::Sum(left, right) => {
                let left = left.map(|a| f(*a));
                let right = right.map(|b| g(*b));
                match (left, right) {
                    (Some(l), Some(r)) => l.hull(r),
                    (Some(only), None) | (None, Some(only)) => only,
                    (None, None) => unreachable!("a coproduct may hold one alternative at least"),
                }
            }
            other => unreachable!("a coproduct is bounded by a sum, not {other:?}"),
        })
    }
}

impl<A, U, V> Distl<A, U, V> for IntervalCat {
    fn distl(&self) -> Interval<(A, Sum2<U, V>), Sum2<(A, U), (A, V)>> {
        Interval::new(|bounds| {
            let (a, sum) = pair(bounds);
            let Iv::Sum(u, v) = sum else { unreachable!("a coproduct is bounded by a sum") };
            Iv::Sum(u.map(|u| Box::new(Iv::pair(a.clone(), *u))), v.map(|v| Box::new(Iv::pair(a.clone(), *v))))
        })
    }
}

impl<U, V, B> Distr<U, V, B> for IntervalCat {
    fn distr(&self) -> Interval<(Sum2<U, V>, B), Sum2<(U, B), (V, B)>> {
        Interval::new(|bounds| {
            let (sum, b) = pair(bounds);
            let Iv::Sum(u, v) = sum else { unreachable!("a coproduct is bounded by a sum") };
            Iv::Sum(u.map(|u| Box::new(Iv::pair(*u, b.clone()))), v.map(|v| Box::new(Iv::pair(*v, b.clone()))))
        })
    }
}

/// A function object is bounded by the analysis it carries, so applying it bounds its result exactly
/// as the analysis would.
impl<A, B> Apply<A, B> for IntervalCat {
    fn apply(&self) -> Interval<(Interval<A, B>, A), B> {
        Interval::new(|bounds| match pair(bounds) {
            (Iv::Fn(f), a) => f.bounds(a),
            (other, _) => unreachable!("an exponential is bounded by a function, not {other:?}"),
        })
    }
}

impl<A, B, C> Curry<A, B, C> for IntervalCat {
    fn curry(&self, f: Interval<(A, B), C>) -> Interval<A, Interval<B, C>> {
        let f = f.bounds;
        Interval::new(move |a: Iv| {
            let f = f.clone();
            Iv::Fn(BoundsFn(Rc::new(move |b| f(Iv::pair(a.clone(), b)))))
        })
    }
}
