use alux_shape::Sum2;
use aluxcat_array::{Indexed, Project, Tabulate};
use aluxcat_category::{
    Cartesian, Category, Cocartesian, Compose, Constant, Distl, Distr, Exl, Exr, Fork, Identity, Inl, Inr, It, Join,
    Terminal,
};
use core::fmt::{self, Debug, Formatter};
use std::rc::Rc;

/// How much of a value is needed, concat's `Demand`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Demand {
    /// None of it.
    Nothing,
    /// All of it.
    All,
    /// Each component of a pair, as demanded.
    Pair(Box<Demand>, Box<Demand>),
    /// Each alternative of a sum, as demanded where it is the one held.
    Sum(Box<Demand>, Box<Demand>),
    /// Each component of an array, as demanded.
    Array(Vec<Demand>),
}

impl Demand {
    /// `pairD`: the demand on a pair, `Nothing` or `All` when both components are.
    pub fn pair(a: Demand, b: Demand) -> Demand {
        match (a, b) {
            (Demand::Nothing, Demand::Nothing) => Demand::Nothing,
            (Demand::All, Demand::All) => Demand::All,
            (a, b) => Demand::Pair(Box::new(a), Box::new(b)),
        }
    }

    /// `unpairD`: the demands on a pair's components.
    pub fn unpair(self) -> (Demand, Demand) {
        match self {
            Demand::Pair(a, b) => (*a, *b),
            Demand::Sum(..) | Demand::Array(_) => unreachable!("a pair is demanded as a pair"),
            whole => (whole.clone(), whole),
        }
    }

    /// `plusD`: the demand on a sum, `Nothing` or `All` when both alternatives are.
    pub fn sum(a: Demand, b: Demand) -> Demand {
        match (a, b) {
            (Demand::Nothing, Demand::Nothing) => Demand::Nothing,
            (Demand::All, Demand::All) => Demand::All,
            (a, b) => Demand::Sum(Box::new(a), Box::new(b)),
        }
    }

    /// `unplusD`: the demands on a sum's alternatives.
    pub fn unsum(self) -> (Demand, Demand) {
        match self {
            Demand::Sum(a, b) => (*a, *b),
            Demand::Pair(..) | Demand::Array(_) => unreachable!("a sum is demanded as a sum"),
            whole => (whole.clone(), whole),
        }
    }

    /// The demand on an array of `n`, `Nothing` or `All` when every component is.
    pub fn array(items: Vec<Demand>) -> Demand {
        if items.iter().all(|d| *d == Demand::Nothing) {
            Demand::Nothing
        } else if items.iter().all(|d| *d == Demand::All) {
            Demand::All
        } else {
            Demand::Array(items)
        }
    }

    /// The demands on an array's `n` components.
    pub fn unarray(self, n: usize) -> Vec<Demand> {
        match self {
            Demand::Array(items) => items,
            Demand::Pair(..) | Demand::Sum(..) => unreachable!("an array is demanded as an array"),
            whole => vec![whole; n],
        }
    }

    /// `lubD`: what either demand needs.
    #[must_use]
    pub fn lub(self, other: Demand) -> Demand {
        match (self, other) {
            (Demand::Nothing, d) | (d, Demand::Nothing) => d,
            (Demand::All, _) | (_, Demand::All) => Demand::All,
            (Demand::Pair(a, b), Demand::Pair(c, d)) => Demand::pair(a.lub(*c), b.lub(*d)),
            (Demand::Sum(a, b), Demand::Sum(c, d)) => Demand::sum(a.lub(*c), b.lub(*d)),
            (Demand::Array(xs), Demand::Array(ys)) => {
                Demand::array(xs.into_iter().zip(ys).map(|(x, y)| x.lub(y)).collect())
            }
            (a, b) => unreachable!("demands on one value have one shape, not {a:?} and {b:?}"),
        }
    }
}

/// The category of demand transformers, concat's `:-?`: a morphism from `A` to `B` answers, for a
/// demand on its output, the demand it makes on its input. It runs backward, as strictness analysis
/// does.
#[derive(Clone, Copy, Debug, Default)]
pub struct DemandCat;

/// The demand on an `A` that a demand on a `B` makes: the morphism of [`DemandCat`].
pub struct Needs<A, B> {
    back: Rc<dyn Fn(Demand) -> Demand>,
    objects: core::marker::PhantomData<fn(A) -> B>,
}

impl<A, B> Needs<A, B> {
    /// States a morphism by the demand it makes for each demand on it.
    pub fn new(back: impl Fn(Demand) -> Demand + 'static) -> Self {
        Self { back: Rc::new(back), objects: core::marker::PhantomData }
    }

    /// The demand on the input when the output is demanded as `d`.
    pub fn needs(&self, d: Demand) -> Demand {
        (self.back)(d)
    }
}

impl<A, B> Clone for Needs<A, B> {
    fn clone(&self) -> Self {
        Self { back: self.back.clone(), objects: core::marker::PhantomData }
    }
}

impl<A, B> Debug for Needs<A, B> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "needs {:?} for all", self.needs(Demand::All))
    }
}

/// A primitive that reads all its input when any of its output is needed.
pub(crate) fn strict<A, B>() -> Needs<A, B> {
    Needs::new(|d| if d == Demand::Nothing { Demand::Nothing } else { Demand::All })
}

impl Category for DemandCat {
    type Hom<A, B> = Needs<A, B>;
}

impl Cartesian for DemandCat {
    type Prod<A, B> = (A, B);
}

impl Cocartesian for DemandCat {
    type Coprod<A, B> = Sum2<A, B>;
}

impl Terminal for DemandCat {
    type Unit = ();
}

impl Indexed for DemandCat {
    type Arr<A, const N: usize> = [A; N];
}

impl<A> Identity<A> for DemandCat {
    fn id(&self) -> Needs<A, A> {
        Needs::new(|d| d)
    }
}

impl<A, B, C> Compose<A, B, C> for DemandCat {
    /// What `f` needs for what `g` needs.
    fn compose(&self, g: Needs<B, C>, f: Needs<A, B>) -> Needs<A, C> {
        let (f, g) = (f.back, g.back);
        Needs::new(move |d| f(g(d)))
    }
}

impl<A, B> Exl<A, B> for DemandCat {
    fn exl(&self) -> Needs<(A, B), A> {
        Needs::new(|d| Demand::pair(d, Demand::Nothing))
    }
}

impl<A, B> Exr<A, B> for DemandCat {
    fn exr(&self) -> Needs<(A, B), B> {
        Needs::new(|d| Demand::pair(Demand::Nothing, d))
    }
}

impl<A, C, D> Fork<A, C, D> for DemandCat {
    /// What either side needs.
    fn fork(&self, f: Needs<A, C>, g: Needs<A, D>) -> Needs<A, (C, D)> {
        let (f, g) = (f.back, g.back);
        Needs::new(move |d| {
            let (left, right) = d.unpair();
            f(left).lub(g(right))
        })
    }
}

impl<A> It<A> for DemandCat {
    fn it(&self) -> Needs<A, ()> {
        Needs::new(|_| Demand::Nothing)
    }
}

impl<A, B> Constant<A, B> for DemandCat {
    /// A constant needs nothing of its input.
    fn constant(&self, _: B) -> Needs<A, B> {
        Needs::new(|_| Demand::Nothing)
    }
}

impl<A, B> Inl<A, B> for DemandCat {
    fn inl(&self) -> Needs<A, Sum2<A, B>> {
        Needs::new(|d| d.unsum().0)
    }
}

impl<A, B> Inr<A, B> for DemandCat {
    fn inr(&self) -> Needs<B, Sum2<A, B>> {
        Needs::new(|d| d.unsum().1)
    }
}

impl<A, B, C> Join<A, B, C> for DemandCat {
    /// Each alternative needs what its branch does.
    fn join(&self, f: Needs<A, C>, g: Needs<B, C>) -> Needs<Sum2<A, B>, C> {
        let (f, g) = (f.back, g.back);
        Needs::new(move |d| Demand::sum(f(d.clone()), g(d)))
    }
}

impl<A, U, V> Distl<A, U, V> for DemandCat {
    /// `(a, u + v)` needs of `a` what either alternative does.
    fn distl(&self) -> Needs<(A, Sum2<U, V>), Sum2<(A, U), (A, V)>> {
        Needs::new(|d| {
            let (left, right) = d.unsum();
            let ((a1, u), (a2, v)) = (left.unpair(), right.unpair());
            Demand::pair(a1.lub(a2), Demand::sum(u, v))
        })
    }
}

impl<U, V, B> Distr<U, V, B> for DemandCat {
    fn distr(&self) -> Needs<(Sum2<U, V>, B), Sum2<(U, B), (V, B)>> {
        Needs::new(|d| {
            let (left, right) = d.unsum();
            let ((u, b1), (v, b2)) = (left.unpair(), right.unpair());
            Demand::pair(Demand::sum(u, v), b1.lub(b2))
        })
    }
}

impl<A, const N: usize> Project<A, N> for DemandCat {
    fn project(&self, index: usize) -> Needs<[A; N], A> {
        Needs::new(move |d| {
            let mut items = vec![Demand::Nothing; N];
            items[index] = d;
            Demand::array(items)
        })
    }
}

impl<A, B, const N: usize> Tabulate<A, B, N> for DemandCat {
    /// What any component needs.
    fn tabulate(&self, fs: [Needs<A, B>; N]) -> Needs<A, [B; N]> {
        let fs = fs.map(|f| f.back);
        Needs::new(move |d| d.unarray(N).into_iter().zip(&fs).fold(Demand::Nothing, |need, (d, f)| need.lub(f(d))))
    }
}
