use alux_shape::Sum2;
use core::fmt::{self, Debug, Formatter};
use std::rc::Rc;

/// What a value can be: a range per number, the truths a boolean can have, and so on through
/// products and coproducts.
#[derive(Clone, Debug, PartialEq)]
pub enum Iv {
    /// A number in `[lo, hi]`.
    Range(f64, f64),
    /// A truth value that may be true, false, or either.
    Truth {
        /// Whether it may be true.
        may_true: bool,
        /// Whether it may be false.
        may_false: bool,
    },
    /// A pair, each component within its own bounds.
    Pair(Box<Iv>, Box<Iv>),
    /// A coproduct: the bounds of each alternative it may hold, `None` for one it cannot.
    Sum(Option<Box<Iv>>, Option<Box<Iv>>),
    /// An array, each component within its own bounds.
    Array(Vec<Iv>),
    /// The unit.
    Unit,
    /// A function: the bounds it answers for each bounds of its argument.
    Fn(BoundsFn),
}

/// The bounds a function object answers for each bounds of its argument.
#[derive(Clone)]
pub struct BoundsFn(pub Rc<dyn Fn(Iv) -> Iv>);

impl BoundsFn {
    /// What the function can answer for an argument within `input`.
    pub fn bounds(&self, input: Iv) -> Iv {
        (self.0)(input)
    }
}

impl Debug for BoundsFn {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("fn")
    }
}

/// Two function bounds are equal when they are the same analysis.
impl PartialEq for BoundsFn {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Iv {
    /// The numbers from `lo` to `hi`.
    pub fn range(lo: f64, hi: f64) -> Iv {
        Iv::Range(lo.min(hi), lo.max(hi))
    }

    /// A pair of bounds.
    pub fn pair(left: Iv, right: Iv) -> Iv {
        Iv::Pair(Box::new(left), Box::new(right))
    }

    /// A truth that is `value`.
    pub fn truth(value: bool) -> Iv {
        Iv::Truth { may_true: value, may_false: !value }
    }

    /// The least bounds holding both: the hull of two ranges, the union of truths and alternatives.
    #[must_use]
    pub fn hull(self, other: Iv) -> Iv {
        match (self, other) {
            (Iv::Range(a, b), Iv::Range(c, d)) => Iv::Range(a.min(c), b.max(d)),
            (Iv::Truth { may_true: t1, may_false: f1 }, Iv::Truth { may_true: t2, may_false: f2 }) => {
                Iv::Truth { may_true: t1 || t2, may_false: f1 || f2 }
            }
            (Iv::Pair(a, b), Iv::Pair(c, d)) => Iv::pair(a.hull(*c), b.hull(*d)),
            (Iv::Sum(a, b), Iv::Sum(c, d)) => Iv::Sum(either(a, c), either(b, d)),
            (Iv::Array(a), Iv::Array(b)) => Iv::Array(a.into_iter().zip(b).map(|(a, b)| a.hull(b)).collect()),
            (Iv::Unit, Iv::Unit) => Iv::Unit,
            (Iv::Fn(f), Iv::Fn(g)) => Iv::Fn(BoundsFn(Rc::new(move |x: Iv| f.bounds(x.clone()).hull(g.bounds(x))))),
            (left, right) => unreachable!("bounds of one object have one shape, not {left:?} and {right:?}"),
        }
    }

    /// Whether every value `other` allows, this allows too.
    pub fn includes(&self, other: &Iv) -> bool {
        match (self, other) {
            (Iv::Range(a, b), Iv::Range(c, d)) => a <= c && d <= b || c.is_nan() || d.is_nan(),
            (Iv::Truth { may_true: t1, may_false: f1 }, Iv::Truth { may_true: t2, may_false: f2 }) => {
                (*t1 || !*t2) && (*f1 || !*f2)
            }
            (Iv::Pair(a, b), Iv::Pair(c, d)) => a.includes(c) && b.includes(d),
            (Iv::Sum(a, b), Iv::Sum(c, d)) => within(a.as_deref(), c.as_deref()) && within(b.as_deref(), d.as_deref()),
            (Iv::Array(a), Iv::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.includes(b)),
            (Iv::Unit, Iv::Unit) => true,
            // Inclusion of functions is not decidable by sampling; the same analysis includes itself.
            (Iv::Fn(f), Iv::Fn(g)) => f == g,
            _ => false,
        }
    }
}

fn either(a: Option<Box<Iv>>, b: Option<Box<Iv>>) -> Option<Box<Iv>> {
    match (a, b) {
        (Some(a), Some(b)) => Some(Box::new(a.hull(*b))),
        (a, b) => a.or(b),
    }
}

fn within(outer: Option<&Iv>, inner: Option<&Iv>) -> bool {
    match (outer, inner) {
        (_, None) => true,
        (Some(outer), Some(inner)) => outer.includes(inner),
        (None, Some(_)) => false,
    }
}

/// A value as the bounds holding exactly it.
pub trait Bounded {
    /// The bounds of this one value.
    fn point(&self) -> Iv;
}

/// States `Bounded` for a number type, as the range of one number.
macro_rules! bounded {
    ($($ty:ty),+) => {$(
        impl Bounded for $ty {
            #[allow(clippy::cast_precision_loss, clippy::cast_lossless)]
            fn point(&self) -> Iv {
                Iv::Range(*self as f64, *self as f64)
            }
        }
    )+};
}

bounded!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64);

impl Bounded for bool {
    fn point(&self) -> Iv {
        Iv::truth(*self)
    }
}

impl Bounded for () {
    fn point(&self) -> Iv {
        Iv::Unit
    }
}

impl<A, B> Bounded for (A, B)
where
    A: Bounded,
    B: Bounded,
{
    fn point(&self) -> Iv {
        Iv::pair(self.0.point(), self.1.point())
    }
}

impl<A, B> Bounded for Sum2<A, B>
where
    A: Bounded,
    B: Bounded,
{
    fn point(&self) -> Iv {
        match self {
            Sum2::A(a) => Iv::Sum(Some(Box::new(a.point())), None),
            Sum2::B(b) => Iv::Sum(None, Some(Box::new(b.point()))),
        }
    }
}

impl<A, const N: usize> Bounded for [A; N]
where
    A: Bounded,
{
    fn point(&self) -> Iv {
        Iv::Array(self.iter().map(Bounded::point).collect())
    }
}
