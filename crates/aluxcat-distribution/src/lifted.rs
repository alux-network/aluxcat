//! The deterministic primitives: each answers the function `FnCat` states for it, with certainty.

use crate::{Dist, DistCat};
use alux_shape::Sum2;
use aluxcat_category::{Constant, Distl, Distr, Exl, Exr, Identity, Inl, Inr, It};
use aluxcat_fn::FnCat;
use aluxcat_num::{
    Boolean, Conditional, Convert, Equality, Floating, Fractional, Integral, Logic, MinMax, Num, Order, RealFrac, Truth,
};
use aluxcat_rep::{Alternatives, Fields};

impl Boolean for DistCat {
    type Bool = bool;
}

impl Truth for DistCat {
    fn truth(&self, value: bool) -> bool {
        value
    }
}

impl<A, B> Constant<A, B> for DistCat
where
    A: 'static,
    B: Clone + 'static,
{
    fn constant(&self, b: B) -> Dist<A, B> {
        Dist::pure(FnCat.constant(b))
    }
}

impl<A> Identity<A> for DistCat
where
    A: 'static,
{
    fn id(&self) -> Dist<A, A> {
        Dist::pure(Identity::<A>::id(&FnCat))
    }
}

impl<A, B> Exl<A, B> for DistCat
where
    A: 'static,
    B: 'static,
{
    fn exl(&self) -> Dist<(A, B), A> {
        Dist::pure(Exl::<A, B>::exl(&FnCat))
    }
}

impl<A, B> Exr<A, B> for DistCat
where
    A: 'static,
    B: 'static,
{
    fn exr(&self) -> Dist<(A, B), B> {
        Dist::pure(Exr::<A, B>::exr(&FnCat))
    }
}

impl<A> It<A> for DistCat
where
    A: 'static,
{
    fn it(&self) -> Dist<A, ()> {
        Dist::pure(It::<A>::it(&FnCat))
    }
}

impl<A, B> Inl<A, B> for DistCat
where
    A: 'static,
    B: 'static,
{
    fn inl(&self) -> Dist<A, Sum2<A, B>> {
        Dist::pure(Inl::<A, B>::inl(&FnCat))
    }
}

impl<A, B> Inr<A, B> for DistCat
where
    A: 'static,
    B: 'static,
{
    fn inr(&self) -> Dist<B, Sum2<A, B>> {
        Dist::pure(Inr::<A, B>::inr(&FnCat))
    }
}

impl<A, U, V> Distl<A, U, V> for DistCat
where
    A: 'static,
    U: 'static,
    V: 'static,
{
    fn distl(&self) -> Dist<(A, Sum2<U, V>), Sum2<(A, U), (A, V)>> {
        Dist::pure(Distl::<A, U, V>::distl(&FnCat))
    }
}

impl<U, V, B> Distr<U, V, B> for DistCat
where
    U: 'static,
    V: 'static,
    B: 'static,
{
    fn distr(&self) -> Dist<(Sum2<U, V>, B), Sum2<(U, B), (V, B)>> {
        Dist::pure(Distr::<U, V, B>::distr(&FnCat))
    }
}

impl Logic for DistCat {
    fn not(&self) -> Dist<bool, bool> {
        Dist::pure(FnCat.not())
    }

    fn and(&self) -> Dist<(bool, bool), bool> {
        Dist::pure(FnCat.and())
    }

    fn or(&self) -> Dist<(bool, bool), bool> {
        Dist::pure(FnCat.or())
    }

    fn xor(&self) -> Dist<(bool, bool), bool> {
        Dist::pure(FnCat.xor())
    }
}

impl<A> Conditional<A> for DistCat
where
    FnCat: Conditional<A>,
    A: 'static,
{
    fn if_then_else(&self) -> Dist<(bool, (A, A)), A> {
        Dist::pure(Conditional::<A>::if_then_else(&FnCat))
    }
}

impl<A> Equality<A> for DistCat
where
    FnCat: Equality<A>,
    A: 'static,
{
    fn equal(&self) -> Dist<(A, A), bool> {
        Dist::pure(Equality::<A>::equal(&FnCat))
    }

    fn not_equal(&self) -> Dist<(A, A), bool> {
        Dist::pure(Equality::<A>::not_equal(&FnCat))
    }
}

impl<A> Order<A> for DistCat
where
    FnCat: Order<A>,
    A: 'static,
{
    fn less_than(&self) -> Dist<(A, A), bool> {
        Dist::pure(Order::<A>::less_than(&FnCat))
    }

    fn greater_than(&self) -> Dist<(A, A), bool> {
        Dist::pure(Order::<A>::greater_than(&FnCat))
    }

    fn less_or_equal(&self) -> Dist<(A, A), bool> {
        Dist::pure(Order::<A>::less_or_equal(&FnCat))
    }

    fn greater_or_equal(&self) -> Dist<(A, A), bool> {
        Dist::pure(Order::<A>::greater_or_equal(&FnCat))
    }
}

impl<A> MinMax<A> for DistCat
where
    FnCat: MinMax<A>,
    A: 'static,
{
    fn min(&self) -> Dist<(A, A), A> {
        Dist::pure(MinMax::<A>::min(&FnCat))
    }

    fn max(&self) -> Dist<(A, A), A> {
        Dist::pure(MinMax::<A>::max(&FnCat))
    }
}

impl<A> Num<A> for DistCat
where
    FnCat: Num<A>,
    A: 'static,
{
    fn negate(&self) -> Dist<A, A> {
        Dist::pure(Num::<A>::negate(&FnCat))
    }

    fn add(&self) -> Dist<(A, A), A> {
        Dist::pure(Num::<A>::add(&FnCat))
    }

    fn sub(&self) -> Dist<(A, A), A> {
        Dist::pure(Num::<A>::sub(&FnCat))
    }

    fn mul(&self) -> Dist<(A, A), A> {
        Dist::pure(Num::<A>::mul(&FnCat))
    }
}

impl<A> Fractional<A> for DistCat
where
    FnCat: Fractional<A>,
    A: 'static,
{
    fn recip(&self) -> Dist<A, A> {
        Dist::pure(Fractional::<A>::recip(&FnCat))
    }

    fn divide(&self) -> Dist<(A, A), A> {
        Dist::pure(Fractional::<A>::divide(&FnCat))
    }
}

impl<A> Floating<A> for DistCat
where
    FnCat: Floating<A>,
    A: 'static,
{
    fn exp(&self) -> Dist<A, A> {
        Dist::pure(Floating::<A>::exp(&FnCat))
    }

    fn log(&self) -> Dist<A, A> {
        Dist::pure(Floating::<A>::log(&FnCat))
    }

    fn sqrt(&self) -> Dist<A, A> {
        Dist::pure(Floating::<A>::sqrt(&FnCat))
    }

    fn sin(&self) -> Dist<A, A> {
        Dist::pure(Floating::<A>::sin(&FnCat))
    }

    fn cos(&self) -> Dist<A, A> {
        Dist::pure(Floating::<A>::cos(&FnCat))
    }
}

impl<A, F> Fields<A, F> for DistCat
where
    FnCat: Fields<A, F>,
    A: 'static,
    F: 'static,
{
    fn repr_fields(&self) -> Dist<A, F> {
        Dist::pure(Fields::<A, F>::repr_fields(&FnCat))
    }

    fn abst_fields(&self) -> Dist<F, A> {
        Dist::pure(Fields::<A, F>::abst_fields(&FnCat))
    }
}

impl<A, S> Alternatives<A, S> for DistCat
where
    FnCat: Alternatives<A, S>,
    A: 'static,
    S: 'static,
{
    fn repr_alternative(&self) -> Dist<A, S> {
        Dist::pure(Alternatives::<A, S>::repr_alternative(&FnCat))
    }

    fn abst_alternative(&self) -> Dist<S, A> {
        Dist::pure(Alternatives::<A, S>::abst_alternative(&FnCat))
    }
}

impl<A> Integral<A> for DistCat
where
    FnCat: Integral<A>,
    A: 'static,
{
    fn quot(&self) -> Dist<(A, A), A> {
        Dist::pure(Integral::<A>::quot(&FnCat))
    }

    fn rem(&self) -> Dist<(A, A), A> {
        Dist::pure(Integral::<A>::rem(&FnCat))
    }
}

impl<A> RealFrac<A> for DistCat
where
    FnCat: RealFrac<A>,
    A: 'static,
{
    fn floor(&self) -> Dist<A, A> {
        Dist::pure(RealFrac::<A>::floor(&FnCat))
    }

    fn ceiling(&self) -> Dist<A, A> {
        Dist::pure(RealFrac::<A>::ceiling(&FnCat))
    }

    fn truncate(&self) -> Dist<A, A> {
        Dist::pure(RealFrac::<A>::truncate(&FnCat))
    }
}

impl<A, B> Convert<A, B> for DistCat
where
    FnCat: Convert<A, B>,
    A: 'static,
    B: 'static,
{
    fn convert(&self) -> Dist<A, B> {
        Dist::pure(Convert::<A, B>::convert(&FnCat))
    }
}
