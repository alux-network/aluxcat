use crate::{FnCat, Function};
use alux_shape::Sum2;
use aluxcat_linear::{Jam, Scale, Unl, Unr, Zero};
use core::ops::Mul;

impl<A, B> Zero<A, B> for FnCat
where
    A: 'static,
    B: Additive + 'static,
{
    fn zero(&self) -> Function<A, B> {
        Function::new(|_| B::zero())
    }
}

impl<S> Scale<S> for FnCat
where
    S: Mul<Output = S> + Clone + 'static,
{
    fn scale(&self, s: S) -> Function<S, S> {
        Function::new(move |x: S| s.clone() * x)
    }
}

impl<A> Jam<A> for FnCat
where
    A: Additive + 'static,
{
    fn jam(&self) -> Function<(A, A), A> {
        Function::new(|(a, b): (A, A)| a.plus(b))
    }
}

impl<A, B> Unl<A, B> for FnCat
where
    A: Additive + 'static,
    B: 'static,
{
    fn unl(&self) -> Function<Sum2<A, B>, A> {
        Function::new(|s| match s {
            Sum2::A(a) => a,
            Sum2::B(_) => A::zero(),
        })
    }
}

impl<A, B> Unr<A, B> for FnCat
where
    A: 'static,
    B: Additive + 'static,
{
    fn unr(&self) -> Function<Sum2<A, B>, B> {
        Function::new(|s| match s {
            Sum2::A(_) => B::zero(),
            Sum2::B(b) => b,
        })
    }
}

/// Values that sum, with a zero: concat's `Additive`. A product sums by its components, so a linear
/// map into a product can sum two of its values.
pub trait Additive {
    /// `zeroV`.
    fn zero() -> Self;

    /// Whether the value is zero.
    fn is_zero(&self) -> bool;

    /// `a ^+^ b`.
    #[must_use]
    fn plus(self, other: Self) -> Self;
}

/// States `Additive` for a number type through its `0` and `+`.
macro_rules! additive {
    ($zero:literal; $($ty:ty),+) => {$(
        impl Additive for $ty {
            fn zero() -> Self {
                $zero
            }

            #[allow(clippy::float_cmp)]
            fn is_zero(&self) -> bool {
                *self == $zero
            }

            fn plus(self, other: Self) -> Self {
                self + other
            }
        }
    )+};
}

additive!(0; i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
additive!(0.0; f32, f64);

/// Truth values sum as bits do: by `xor`, with `false` as zero.
impl Additive for bool {
    fn zero() -> Self {
        false
    }

    fn is_zero(&self) -> bool {
        !*self
    }

    fn plus(self, other: Self) -> Self {
        self ^ other
    }
}

impl Additive for () {
    fn zero() {}

    fn is_zero(&self) -> bool {
        true
    }

    fn plus(self, (): ()) {}
}

impl<A, B> Additive for (A, B)
where
    A: Additive,
    B: Additive,
{
    fn zero() -> Self {
        (A::zero(), B::zero())
    }

    fn is_zero(&self) -> bool {
        self.0.is_zero() && self.1.is_zero()
    }

    fn plus(self, other: Self) -> Self {
        (self.0.plus(other.0), self.1.plus(other.1))
    }
}

/// A change of a coproduct is a change of the alternative it holds. Changes of one alternative sum;
/// a zero change gives way to the other; changes of two different alternatives do not sum.
impl<A, B> Additive for Sum2<A, B>
where
    A: Additive,
    B: Additive,
{
    fn zero() -> Self {
        Sum2::A(A::zero())
    }

    fn is_zero(&self) -> bool {
        match self {
            Sum2::A(a) => a.is_zero(),
            Sum2::B(b) => b.is_zero(),
        }
    }

    fn plus(self, other: Self) -> Self {
        match (self, other) {
            (Sum2::A(a), Sum2::A(b)) => Sum2::A(a.plus(b)),
            (Sum2::B(a), Sum2::B(b)) => Sum2::B(a.plus(b)),
            (zero, change) | (change, zero) if zero.is_zero() => change,
            _ => panic!("changes of two different alternatives do not sum"),
        }
    }
}
