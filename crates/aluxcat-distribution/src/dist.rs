use alux_shape::Sum2;
use aluxcat_array::{Indexed, Project, Tabulate};
use aluxcat_category::{Cartesian, Category, Cocartesian, Compose, Fork, Join, Terminal};
use aluxcat_fn::{FnCat, Function};
use core::any::type_name;
use core::fmt::{self, Debug, Formatter};
use std::rc::Rc;

/// The category of probabilistic functions, concat's `Distribution`: the Kleisli category of finite distributions.
/// Composition runs the second on each outcome of the first, and a fork samples both independently.
#[derive(Clone, Copy, Debug, Default)]
pub struct DistCat;

/// A probabilistic function from `A` to `B`: each input to its outcomes, with their probabilities. The morphism of
/// [`DistCat`].
pub struct Dist<A, B>(Rc<dyn Fn(A) -> Vec<(B, f64)>>);

impl<A, B> Dist<A, B> {
    /// States the function by the outcomes of each input.
    pub fn new(f: impl Fn(A) -> Vec<(B, f64)> + 'static) -> Self {
        Self(Rc::new(f))
    }

    /// The function `f`, answering its value with certainty.
    pub fn pure(f: Function<A, B>) -> Self
    where
        A: 'static,
        B: 'static,
    {
        Self::new(move |a| vec![(f.call(a), 1.0)])
    }

    /// The outcomes of `a`, each once, with its total probability, in the order they first occur.
    pub fn run(&self, a: A) -> Vec<(B, f64)>
    where
        B: PartialEq,
    {
        let mut merged: Vec<(B, f64)> = Vec::new();
        for (b, p) in (self.0)(a) {
            match merged.iter_mut().find(|(seen, _)| *seen == b) {
                Some((_, q)) => *q += p,
                None => merged.push((b, p)),
            }
        }
        merged
    }

    /// The probability that the outcome of `a` satisfies `event`.
    pub fn probability(&self, a: A, event: impl Fn(&B) -> bool) -> f64 {
        (self.0)(a).iter().filter(|(b, _)| event(b)).map(|(_, p)| p).sum()
    }
}

impl<A> Dist<A, f64> {
    /// The mean outcome of `a`.
    pub fn expectation(&self, a: A) -> f64 {
        (self.0)(a).iter().map(|(b, p)| b * p).sum()
    }
}

impl<A, B> Clone for Dist<A, B> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<A, B> Debug for Dist<A, B> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "dist({}) -> {}", type_name::<A>(), type_name::<B>())
    }
}

impl DistCat {
    /// `true` with probability `p`, whatever the input.
    pub fn bernoulli<A>(&self, p: f64) -> Dist<A, bool> {
        Dist::new(move |_| vec![(true, p), (false, 1.0 - p)])
    }

    /// Each of `outcomes` with equal probability, whatever the input.
    pub fn uniform<A, B>(&self, outcomes: Vec<B>) -> Dist<A, B>
    where
        B: Clone + 'static,
    {
        #[allow(clippy::cast_precision_loss)]
        let p = 1.0 / outcomes.len() as f64;
        Dist::new(move |_| outcomes.iter().map(|b| (b.clone(), p)).collect())
    }
}

impl Category for DistCat {
    type Hom<A, B> = Dist<A, B>;
}

impl Cartesian for DistCat {
    type Prod<A, B> = (A, B);
}

impl Cocartesian for DistCat {
    type Coprod<A, B> = Sum2<A, B>;
}

impl Terminal for DistCat {
    type Unit = ();
}

impl<A, B, C> Compose<A, B, C> for DistCat
where
    A: 'static,
    B: 'static,
    C: 'static,
{
    /// `g` on each outcome of `f`, the probabilities multiplied.
    fn compose(&self, g: Dist<B, C>, f: Dist<A, B>) -> Dist<A, C> {
        Dist::new(move |a| {
            (f.0)(a).into_iter().flat_map(|(b, p)| (g.0)(b).into_iter().map(move |(c, q)| (c, p * q))).collect()
        })
    }
}

impl<A, C, D> Fork<A, C, D> for DistCat
where
    A: Clone + 'static,
    C: Clone + 'static,
    D: Clone + 'static,
{
    /// `f` and `g` sampled independently.
    fn fork(&self, f: Dist<A, C>, g: Dist<A, D>) -> Dist<A, (C, D)> {
        Dist::new(move |a: A| {
            let right = (g.0)(a.clone());
            let mut pairs = Vec::new();
            for (c, p) in (f.0)(a) {
                pairs.extend(right.iter().map(|(d, q)| ((c.clone(), d.clone()), p * q)));
            }
            pairs
        })
    }
}

impl<A, B, C> Join<A, B, C> for DistCat
where
    A: 'static,
    B: 'static,
    C: 'static,
{
    fn join(&self, f: Dist<A, C>, g: Dist<B, C>) -> Dist<Sum2<A, B>, C> {
        Dist::new(move |sum| match sum {
            Sum2::A(a) => (f.0)(a),
            Sum2::B(b) => (g.0)(b),
        })
    }
}

impl Indexed for DistCat {
    type Arr<A, const N: usize> = [A; N];
}

impl<A, const N: usize> Project<A, N> for DistCat
where
    A: 'static,
{
    fn project(&self, index: usize) -> Dist<[A; N], A> {
        Dist::pure(Project::<A, N>::project(&FnCat, index))
    }
}

impl<A, B, const N: usize> Tabulate<A, B, N> for DistCat
where
    A: Clone + 'static,
    B: Clone + 'static,
{
    /// Each morphism sampled independently on the same input.
    fn tabulate(&self, fs: [Dist<A, B>; N]) -> Dist<A, [B; N]> {
        Dist::new(move |a: A| {
            let mut partial: Vec<(Vec<B>, f64)> = vec![(Vec::with_capacity(N), 1.0)];
            for f in &fs {
                let outcomes = (f.0)(a.clone());
                partial = partial
                    .into_iter()
                    .flat_map(|(prefix, p)| {
                        outcomes.iter().map(move |(b, q)| {
                            let mut longer = prefix.clone();
                            longer.push(b.clone());
                            (longer, p * q)
                        })
                    })
                    .collect();
            }
            partial
                .into_iter()
                .map(|(items, p)| {
                    let mut items = items.into_iter();
                    (core::array::from_fn(|_| items.next().expect("one outcome per morphism")), p)
                })
                .collect()
        })
    }
}
