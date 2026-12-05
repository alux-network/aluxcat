//! The deterministic primitives: each answers the function `FnCat` states for it, at every point.

use crate::{Local, LocalCat};
use alux_shape::Sum2;
use aluxcat_category::{Constant, Distl, Distr, Exl, Exr, Identity, Inl, Inr, It};
use aluxcat_fn::FnCat;
use aluxcat_num::{
    Boolean, Conditional, Convert, Equality, Floating, Fractional, Integral, Logic, MinMax, Num, Order, RealFrac, Truth,
};
use aluxcat_rep::{Alternatives, Fields};

impl Boolean for LocalCat {
    type Bool = bool;
}

impl Truth for LocalCat {
    fn truth(&self, value: bool) -> bool {
        value
    }
}

impl<A, B> Constant<A, B> for LocalCat
where
    A: 'static,
    B: Clone + 'static,
{
    fn constant(&self, b: B) -> Local<A, B> {
        Local::simple(FnCat.constant(b))
    }
}

impl<A> Identity<A> for LocalCat
where
    A: 'static,
{
    fn id(&self) -> Local<A, A> {
        Local::simple(Identity::<A>::id(&FnCat))
    }
}

impl<A, B> Exl<A, B> for LocalCat
where
    A: 'static,
    B: 'static,
{
    fn exl(&self) -> Local<(A, B), A> {
        Local::simple(Exl::<A, B>::exl(&FnCat))
    }
}

impl<A, B> Exr<A, B> for LocalCat
where
    A: 'static,
    B: 'static,
{
    fn exr(&self) -> Local<(A, B), B> {
        Local::simple(Exr::<A, B>::exr(&FnCat))
    }
}

impl<A> It<A> for LocalCat
where
    A: 'static,
{
    fn it(&self) -> Local<A, ()> {
        Local::simple(It::<A>::it(&FnCat))
    }
}

impl<A, B> Inl<A, B> for LocalCat
where
    A: 'static,
    B: 'static,
{
    fn inl(&self) -> Local<A, Sum2<A, B>> {
        Local::simple(Inl::<A, B>::inl(&FnCat))
    }
}

impl<A, B> Inr<A, B> for LocalCat
where
    A: 'static,
    B: 'static,
{
    fn inr(&self) -> Local<B, Sum2<A, B>> {
        Local::simple(Inr::<A, B>::inr(&FnCat))
    }
}

impl<A, U, V> Distl<A, U, V> for LocalCat
where
    A: 'static,
    U: 'static,
    V: 'static,
{
    fn distl(&self) -> Local<(A, Sum2<U, V>), Sum2<(A, U), (A, V)>> {
        Local::simple(Distl::<A, U, V>::distl(&FnCat))
    }
}

impl<U, V, B> Distr<U, V, B> for LocalCat
where
    U: 'static,
    V: 'static,
    B: 'static,
{
    fn distr(&self) -> Local<(Sum2<U, V>, B), Sum2<(U, B), (V, B)>> {
        Local::simple(Distr::<U, V, B>::distr(&FnCat))
    }
}

impl Logic for LocalCat {
    fn not(&self) -> Local<bool, bool> {
        Local::simple(FnCat.not())
    }

    fn and(&self) -> Local<(bool, bool), bool> {
        Local::simple(FnCat.and())
    }

    fn or(&self) -> Local<(bool, bool), bool> {
        Local::simple(FnCat.or())
    }

    fn xor(&self) -> Local<(bool, bool), bool> {
        Local::simple(FnCat.xor())
    }
}

impl<A> Conditional<A> for LocalCat
where
    FnCat: Conditional<A>,
    A: 'static,
{
    fn if_then_else(&self) -> Local<(bool, (A, A)), A> {
        Local::simple(Conditional::<A>::if_then_else(&FnCat))
    }
}

impl<A> Equality<A> for LocalCat
where
    FnCat: Equality<A>,
    A: 'static,
{
    fn equal(&self) -> Local<(A, A), bool> {
        Local::simple(Equality::<A>::equal(&FnCat))
    }

    fn not_equal(&self) -> Local<(A, A), bool> {
        Local::simple(Equality::<A>::not_equal(&FnCat))
    }
}

impl<A> Order<A> for LocalCat
where
    FnCat: Order<A>,
    A: 'static,
{
    fn less_than(&self) -> Local<(A, A), bool> {
        Local::simple(Order::<A>::less_than(&FnCat))
    }

    fn greater_than(&self) -> Local<(A, A), bool> {
        Local::simple(Order::<A>::greater_than(&FnCat))
    }

    fn less_or_equal(&self) -> Local<(A, A), bool> {
        Local::simple(Order::<A>::less_or_equal(&FnCat))
    }

    fn greater_or_equal(&self) -> Local<(A, A), bool> {
        Local::simple(Order::<A>::greater_or_equal(&FnCat))
    }
}

impl<A> MinMax<A> for LocalCat
where
    FnCat: MinMax<A>,
    A: 'static,
{
    fn min(&self) -> Local<(A, A), A> {
        Local::simple(MinMax::<A>::min(&FnCat))
    }

    fn max(&self) -> Local<(A, A), A> {
        Local::simple(MinMax::<A>::max(&FnCat))
    }
}

impl<A> Num<A> for LocalCat
where
    FnCat: Num<A>,
    A: 'static,
{
    fn negate(&self) -> Local<A, A> {
        Local::simple(Num::<A>::negate(&FnCat))
    }

    fn add(&self) -> Local<(A, A), A> {
        Local::simple(Num::<A>::add(&FnCat))
    }

    fn sub(&self) -> Local<(A, A), A> {
        Local::simple(Num::<A>::sub(&FnCat))
    }

    fn mul(&self) -> Local<(A, A), A> {
        Local::simple(Num::<A>::mul(&FnCat))
    }
}

impl<A> Fractional<A> for LocalCat
where
    FnCat: Fractional<A>,
    A: 'static,
{
    fn recip(&self) -> Local<A, A> {
        Local::simple(Fractional::<A>::recip(&FnCat))
    }

    fn divide(&self) -> Local<(A, A), A> {
        Local::simple(Fractional::<A>::divide(&FnCat))
    }
}

impl<A> Floating<A> for LocalCat
where
    FnCat: Floating<A>,
    A: 'static,
{
    fn exp(&self) -> Local<A, A> {
        Local::simple(Floating::<A>::exp(&FnCat))
    }

    fn log(&self) -> Local<A, A> {
        Local::simple(Floating::<A>::log(&FnCat))
    }

    fn sqrt(&self) -> Local<A, A> {
        Local::simple(Floating::<A>::sqrt(&FnCat))
    }

    fn sin(&self) -> Local<A, A> {
        Local::simple(Floating::<A>::sin(&FnCat))
    }

    fn cos(&self) -> Local<A, A> {
        Local::simple(Floating::<A>::cos(&FnCat))
    }
}

impl<A, F> Fields<A, F> for LocalCat
where
    FnCat: Fields<A, F>,
    A: 'static,
    F: 'static,
{
    fn repr_fields(&self) -> Local<A, F> {
        Local::simple(Fields::<A, F>::repr_fields(&FnCat))
    }

    fn abst_fields(&self) -> Local<F, A> {
        Local::simple(Fields::<A, F>::abst_fields(&FnCat))
    }
}

impl<A, S> Alternatives<A, S> for LocalCat
where
    FnCat: Alternatives<A, S>,
    A: 'static,
    S: 'static,
{
    fn repr_alternative(&self) -> Local<A, S> {
        Local::simple(Alternatives::<A, S>::repr_alternative(&FnCat))
    }

    fn abst_alternative(&self) -> Local<S, A> {
        Local::simple(Alternatives::<A, S>::abst_alternative(&FnCat))
    }
}

impl<A> Integral<A> for LocalCat
where
    FnCat: Integral<A>,
    A: 'static,
{
    fn quot(&self) -> Local<(A, A), A> {
        Local::simple(Integral::<A>::quot(&FnCat))
    }

    fn rem(&self) -> Local<(A, A), A> {
        Local::simple(Integral::<A>::rem(&FnCat))
    }
}

impl<A> RealFrac<A> for LocalCat
where
    FnCat: RealFrac<A>,
    A: 'static,
{
    fn floor(&self) -> Local<A, A> {
        Local::simple(RealFrac::<A>::floor(&FnCat))
    }

    fn ceiling(&self) -> Local<A, A> {
        Local::simple(RealFrac::<A>::ceiling(&FnCat))
    }

    fn truncate(&self) -> Local<A, A> {
        Local::simple(RealFrac::<A>::truncate(&FnCat))
    }
}

impl<A, B> Convert<A, B> for LocalCat
where
    FnCat: Convert<A, B>,
    A: 'static,
    B: 'static,
{
    fn convert(&self) -> Local<A, B> {
        Local::simple(Convert::<A, B>::convert(&FnCat))
    }
}
