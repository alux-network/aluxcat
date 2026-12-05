use alux_shape::Sum2;
use aluxcat_array::{Indexed, Project, Tabulate};
use aluxcat_category::{
    Cartesian, Category, Cocartesian, Compose, Constant, Distl, Distr, Exl, Exr, Fork, Identity, Inl, Inr, It, Join,
    Terminal,
};
use core::fmt::{self, Debug, Formatter};
use core::marker::PhantomData;
use std::rc::Rc;

/// A value as a power series in one variable `t`, truncated: each number its coefficients
/// `c₀ + c₁t + c₂t² + …`, and everything else as it is, read at `t = 0`.
#[derive(Clone, Debug, PartialEq)]
pub enum Taylor {
    /// `()`.
    Unit,
    /// A truth value, at `t = 0`.
    Truth(bool),
    /// A number's coefficients, lowest first.
    Number(Vec<f64>),
    /// A pair.
    Pair(Box<Taylor>, Box<Taylor>),
    /// The left alternative.
    Left(Box<Taylor>),
    /// The right alternative.
    Right(Box<Taylor>),
    /// An array.
    Array(Vec<Taylor>),
}

impl Taylor {
    /// A number's coefficients.
    ///
    /// # Panics
    ///
    /// When the value is not a number.
    pub fn coefficients(&self) -> &[f64] {
        match self {
            Taylor::Number(cs) => cs,
            other => panic!("a number, not {other:?}"),
        }
    }

    pub(crate) fn pair(self) -> (Taylor, Taylor) {
        match self {
            Taylor::Pair(a, b) => (*a, *b),
            other => unreachable!("a pair, not {other:?}"),
        }
    }

    pub(crate) fn numbers(self) -> (Vec<f64>, Vec<f64>) {
        let (a, b) = self.pair();
        (a.coefficients().to_vec(), b.coefficients().to_vec())
    }
}

/// The category of maps of truncated power series, after concat's `Polynomial`: a morphism maps the
/// series of its input to the series of its output, each number to `order` coefficients. Feeding
/// `a + t` answers the Taylor coefficients of a function at `a`, `f⁽ᵏ⁾(a) / k!`.
#[derive(Clone, Copy, Debug)]
pub struct SeriesCat {
    /// How many coefficients each number keeps.
    pub order: usize,
}

/// A map of power series: the morphism of [`SeriesCat`].
pub struct Series<A, B> {
    f: Rc<dyn Fn(Taylor) -> Taylor>,
    objects: PhantomData<fn(A) -> B>,
}

impl<A, B> Series<A, B> {
    /// States the map.
    pub fn new(f: impl Fn(Taylor) -> Taylor + 'static) -> Self {
        Self { f: Rc::new(f), objects: PhantomData }
    }

    /// The series of the output, for the series of the input.
    pub fn call(&self, input: Taylor) -> Taylor {
        (self.f)(input)
    }
}

impl<A, B> Clone for Series<A, B> {
    fn clone(&self) -> Self {
        Self { f: self.f.clone(), objects: PhantomData }
    }
}

impl<A, B> Debug for Series<A, B> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("series map")
    }
}

impl SeriesCat {
    /// The series `a + t`, to this order: the variable at `a`.
    pub fn variable(&self, a: f64) -> Taylor {
        let mut cs = vec![0.0; self.order];
        cs[0] = a;
        if self.order > 1 {
            cs[1] = 1.0;
        }
        Taylor::Number(cs)
    }

    /// The Taylor coefficients of `f` at `a`: `f⁽ᵏ⁾(a) / k!` for `k` below the order.
    pub fn taylor(&self, f: &Series<f64, f64>, a: f64) -> Vec<f64> {
        f.call(self.variable(a)).coefficients().to_vec()
    }

    /// A constant as a series, to this order.
    pub(crate) fn number(self, c: f64) -> Vec<f64> {
        let mut cs = vec![0.0; self.order];
        cs[0] = c;
        cs
    }
}

/// A value as a constant series, each number to `order` coefficients.
pub trait AsSeries {
    /// The constant series of the value.
    fn as_series(&self, order: usize) -> Taylor;
}

impl AsSeries for f64 {
    fn as_series(&self, order: usize) -> Taylor {
        let mut cs = vec![0.0; order];
        cs[0] = *self;
        Taylor::Number(cs)
    }
}

impl AsSeries for bool {
    fn as_series(&self, _: usize) -> Taylor {
        Taylor::Truth(*self)
    }
}

impl AsSeries for () {
    fn as_series(&self, _: usize) -> Taylor {
        Taylor::Unit
    }
}

impl<A, B> AsSeries for (A, B)
where
    A: AsSeries,
    B: AsSeries,
{
    fn as_series(&self, order: usize) -> Taylor {
        Taylor::Pair(Box::new(self.0.as_series(order)), Box::new(self.1.as_series(order)))
    }
}

impl Category for SeriesCat {
    type Hom<A, B> = Series<A, B>;
}

impl Cartesian for SeriesCat {
    type Prod<A, B> = (A, B);
}

impl Cocartesian for SeriesCat {
    type Coprod<A, B> = Sum2<A, B>;
}

impl Terminal for SeriesCat {
    type Unit = ();
}

impl Indexed for SeriesCat {
    type Arr<A, const N: usize> = [A; N];
}

impl<A> Identity<A> for SeriesCat {
    fn id(&self) -> Series<A, A> {
        Series::new(|x| x)
    }
}

impl<A, B, C> Compose<A, B, C> for SeriesCat {
    /// Series composition: `g`'s series of `f`'s.
    fn compose(&self, g: Series<B, C>, f: Series<A, B>) -> Series<A, C> {
        let (f, g) = (f.f, g.f);
        Series::new(move |x| g(f(x)))
    }
}

impl<A, B> Exl<A, B> for SeriesCat {
    fn exl(&self) -> Series<(A, B), A> {
        Series::new(|x| x.pair().0)
    }
}

impl<A, B> Exr<A, B> for SeriesCat {
    fn exr(&self) -> Series<(A, B), B> {
        Series::new(|x| x.pair().1)
    }
}

impl<A, C, D> Fork<A, C, D> for SeriesCat {
    fn fork(&self, f: Series<A, C>, g: Series<A, D>) -> Series<A, (C, D)> {
        let (f, g) = (f.f, g.f);
        Series::new(move |x: Taylor| Taylor::Pair(Box::new(f(x.clone())), Box::new(g(x))))
    }
}

impl<A> It<A> for SeriesCat {
    fn it(&self) -> Series<A, ()> {
        Series::new(|_| Taylor::Unit)
    }
}

impl<A, B> Constant<A, B> for SeriesCat
where
    B: AsSeries,
{
    /// A constant series.
    fn constant(&self, b: B) -> Series<A, B> {
        let value = b.as_series(self.order);
        Series::new(move |_| value.clone())
    }
}

impl<A, B> Inl<A, B> for SeriesCat {
    fn inl(&self) -> Series<A, Sum2<A, B>> {
        Series::new(|x| Taylor::Left(Box::new(x)))
    }
}

impl<A, B> Inr<A, B> for SeriesCat {
    fn inr(&self) -> Series<B, Sum2<A, B>> {
        Series::new(|x| Taylor::Right(Box::new(x)))
    }
}

impl<A, B, C> Join<A, B, C> for SeriesCat {
    fn join(&self, f: Series<A, C>, g: Series<B, C>) -> Series<Sum2<A, B>, C> {
        let (f, g) = (f.f, g.f);
        Series::new(move |x| match x {
            Taylor::Left(a) => f(*a),
            Taylor::Right(b) => g(*b),
            other => unreachable!("a sum, not {other:?}"),
        })
    }
}

impl<A, U, V> Distl<A, U, V> for SeriesCat {
    fn distl(&self) -> Series<(A, Sum2<U, V>), Sum2<(A, U), (A, V)>> {
        Series::new(|x| {
            let (a, sum) = x.pair();
            match sum {
                Taylor::Left(u) => Taylor::Left(Box::new(Taylor::Pair(Box::new(a), u))),
                Taylor::Right(v) => Taylor::Right(Box::new(Taylor::Pair(Box::new(a), v))),
                other => unreachable!("a sum, not {other:?}"),
            }
        })
    }
}

impl<U, V, B> Distr<U, V, B> for SeriesCat {
    fn distr(&self) -> Series<(Sum2<U, V>, B), Sum2<(U, B), (V, B)>> {
        Series::new(|x| {
            let (sum, b) = x.pair();
            match sum {
                Taylor::Left(u) => Taylor::Left(Box::new(Taylor::Pair(u, Box::new(b)))),
                Taylor::Right(v) => Taylor::Right(Box::new(Taylor::Pair(v, Box::new(b)))),
                other => unreachable!("a sum, not {other:?}"),
            }
        })
    }
}

impl<A, const N: usize> Project<A, N> for SeriesCat {
    fn project(&self, index: usize) -> Series<[A; N], A> {
        Series::new(move |x| match x {
            Taylor::Array(mut items) => items.swap_remove(index),
            other => unreachable!("an array, not {other:?}"),
        })
    }
}

impl<A, B, const N: usize> Tabulate<A, B, N> for SeriesCat {
    fn tabulate(&self, fs: [Series<A, B>; N]) -> Series<A, [B; N]> {
        let fs = fs.map(|f| f.f);
        Series::new(move |x: Taylor| Taylor::Array(fs.iter().map(|f| f(x.clone())).collect()))
    }
}
