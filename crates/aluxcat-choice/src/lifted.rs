//! The deterministic primitives: each answers the function `FnCat` states for it, with no parameters.

use crate::{Choice, ChoiceCat};
use alux_shape::Sum2;
use aluxcat_category::{Constant, Distl, Distr, Exl, Exr, Identity, Inl, Inr, It};
use aluxcat_fn::FnCat;
use aluxcat_num::{
    Boolean, Conditional, Convert, Equality, Floating, Fractional, Integral, Logic, MinMax, Num, Order, RealFrac, Truth,
};
use aluxcat_rep::{Alternatives, Fields};

impl Boolean for ChoiceCat {
    type Bool = bool;
}

impl Truth for ChoiceCat {
    fn truth(&self, value: bool) -> bool {
        value
    }
}

impl<A, B> Constant<A, B> for ChoiceCat
where
    A: 'static,
    B: Clone + 'static,
{
    fn constant(&self, b: B) -> Choice<A, B> {
        Choice::exactly(FnCat.constant(b))
    }
}

impl<A> Identity<A> for ChoiceCat
where
    A: 'static,
{
    fn id(&self) -> Choice<A, A> {
        Choice::exactly(Identity::<A>::id(&FnCat))
    }
}

impl<A, B> Exl<A, B> for ChoiceCat
where
    A: 'static,
    B: 'static,
{
    fn exl(&self) -> Choice<(A, B), A> {
        Choice::exactly(Exl::<A, B>::exl(&FnCat))
    }
}

impl<A, B> Exr<A, B> for ChoiceCat
where
    A: 'static,
    B: 'static,
{
    fn exr(&self) -> Choice<(A, B), B> {
        Choice::exactly(Exr::<A, B>::exr(&FnCat))
    }
}

impl<A> It<A> for ChoiceCat
where
    A: 'static,
{
    fn it(&self) -> Choice<A, ()> {
        Choice::exactly(It::<A>::it(&FnCat))
    }
}

impl<A, B> Inl<A, B> for ChoiceCat
where
    A: 'static,
    B: 'static,
{
    fn inl(&self) -> Choice<A, Sum2<A, B>> {
        Choice::exactly(Inl::<A, B>::inl(&FnCat))
    }
}

impl<A, B> Inr<A, B> for ChoiceCat
where
    A: 'static,
    B: 'static,
{
    fn inr(&self) -> Choice<B, Sum2<A, B>> {
        Choice::exactly(Inr::<A, B>::inr(&FnCat))
    }
}

impl<A, U, V> Distl<A, U, V> for ChoiceCat
where
    A: 'static,
    U: 'static,
    V: 'static,
{
    fn distl(&self) -> Choice<(A, Sum2<U, V>), Sum2<(A, U), (A, V)>> {
        Choice::exactly(Distl::<A, U, V>::distl(&FnCat))
    }
}

impl<U, V, B> Distr<U, V, B> for ChoiceCat
where
    U: 'static,
    V: 'static,
    B: 'static,
{
    fn distr(&self) -> Choice<(Sum2<U, V>, B), Sum2<(U, B), (V, B)>> {
        Choice::exactly(Distr::<U, V, B>::distr(&FnCat))
    }
}

impl Logic for ChoiceCat {
    fn not(&self) -> Choice<bool, bool> {
        Choice::exactly(FnCat.not())
    }

    fn and(&self) -> Choice<(bool, bool), bool> {
        Choice::exactly(FnCat.and())
    }

    fn or(&self) -> Choice<(bool, bool), bool> {
        Choice::exactly(FnCat.or())
    }

    fn xor(&self) -> Choice<(bool, bool), bool> {
        Choice::exactly(FnCat.xor())
    }
}

impl<A> Conditional<A> for ChoiceCat
where
    FnCat: Conditional<A>,
    A: 'static,
{
    fn if_then_else(&self) -> Choice<(bool, (A, A)), A> {
        Choice::exactly(Conditional::<A>::if_then_else(&FnCat))
    }
}

impl<A> Equality<A> for ChoiceCat
where
    FnCat: Equality<A>,
    A: 'static,
{
    fn equal(&self) -> Choice<(A, A), bool> {
        Choice::exactly(Equality::<A>::equal(&FnCat))
    }

    fn not_equal(&self) -> Choice<(A, A), bool> {
        Choice::exactly(Equality::<A>::not_equal(&FnCat))
    }
}

impl<A> Order<A> for ChoiceCat
where
    FnCat: Order<A>,
    A: 'static,
{
    fn less_than(&self) -> Choice<(A, A), bool> {
        Choice::exactly(Order::<A>::less_than(&FnCat))
    }

    fn greater_than(&self) -> Choice<(A, A), bool> {
        Choice::exactly(Order::<A>::greater_than(&FnCat))
    }

    fn less_or_equal(&self) -> Choice<(A, A), bool> {
        Choice::exactly(Order::<A>::less_or_equal(&FnCat))
    }

    fn greater_or_equal(&self) -> Choice<(A, A), bool> {
        Choice::exactly(Order::<A>::greater_or_equal(&FnCat))
    }
}

impl<A> MinMax<A> for ChoiceCat
where
    FnCat: MinMax<A>,
    A: 'static,
{
    fn min(&self) -> Choice<(A, A), A> {
        Choice::exactly(MinMax::<A>::min(&FnCat))
    }

    fn max(&self) -> Choice<(A, A), A> {
        Choice::exactly(MinMax::<A>::max(&FnCat))
    }
}

impl<A> Num<A> for ChoiceCat
where
    FnCat: Num<A>,
    A: 'static,
{
    fn negate(&self) -> Choice<A, A> {
        Choice::exactly(Num::<A>::negate(&FnCat))
    }

    fn add(&self) -> Choice<(A, A), A> {
        Choice::exactly(Num::<A>::add(&FnCat))
    }

    fn sub(&self) -> Choice<(A, A), A> {
        Choice::exactly(Num::<A>::sub(&FnCat))
    }

    fn mul(&self) -> Choice<(A, A), A> {
        Choice::exactly(Num::<A>::mul(&FnCat))
    }
}

impl<A> Fractional<A> for ChoiceCat
where
    FnCat: Fractional<A>,
    A: 'static,
{
    fn recip(&self) -> Choice<A, A> {
        Choice::exactly(Fractional::<A>::recip(&FnCat))
    }

    fn divide(&self) -> Choice<(A, A), A> {
        Choice::exactly(Fractional::<A>::divide(&FnCat))
    }
}

impl<A> Floating<A> for ChoiceCat
where
    FnCat: Floating<A>,
    A: 'static,
{
    fn exp(&self) -> Choice<A, A> {
        Choice::exactly(Floating::<A>::exp(&FnCat))
    }

    fn log(&self) -> Choice<A, A> {
        Choice::exactly(Floating::<A>::log(&FnCat))
    }

    fn sqrt(&self) -> Choice<A, A> {
        Choice::exactly(Floating::<A>::sqrt(&FnCat))
    }

    fn sin(&self) -> Choice<A, A> {
        Choice::exactly(Floating::<A>::sin(&FnCat))
    }

    fn cos(&self) -> Choice<A, A> {
        Choice::exactly(Floating::<A>::cos(&FnCat))
    }
}

impl<A, F> Fields<A, F> for ChoiceCat
where
    FnCat: Fields<A, F>,
    A: 'static,
    F: 'static,
{
    fn repr_fields(&self) -> Choice<A, F> {
        Choice::exactly(Fields::<A, F>::repr_fields(&FnCat))
    }

    fn abst_fields(&self) -> Choice<F, A> {
        Choice::exactly(Fields::<A, F>::abst_fields(&FnCat))
    }
}

impl<A, S> Alternatives<A, S> for ChoiceCat
where
    FnCat: Alternatives<A, S>,
    A: 'static,
    S: 'static,
{
    fn repr_alternative(&self) -> Choice<A, S> {
        Choice::exactly(Alternatives::<A, S>::repr_alternative(&FnCat))
    }

    fn abst_alternative(&self) -> Choice<S, A> {
        Choice::exactly(Alternatives::<A, S>::abst_alternative(&FnCat))
    }
}

impl<A> Integral<A> for ChoiceCat
where
    FnCat: Integral<A>,
    A: 'static,
{
    fn quot(&self) -> Choice<(A, A), A> {
        Choice::exactly(Integral::<A>::quot(&FnCat))
    }

    fn rem(&self) -> Choice<(A, A), A> {
        Choice::exactly(Integral::<A>::rem(&FnCat))
    }
}

impl<A> RealFrac<A> for ChoiceCat
where
    FnCat: RealFrac<A>,
    A: 'static,
{
    fn floor(&self) -> Choice<A, A> {
        Choice::exactly(RealFrac::<A>::floor(&FnCat))
    }

    fn ceiling(&self) -> Choice<A, A> {
        Choice::exactly(RealFrac::<A>::ceiling(&FnCat))
    }

    fn truncate(&self) -> Choice<A, A> {
        Choice::exactly(RealFrac::<A>::truncate(&FnCat))
    }
}

impl<A, B> Convert<A, B> for ChoiceCat
where
    FnCat: Convert<A, B>,
    A: 'static,
    B: 'static,
{
    fn convert(&self) -> Choice<A, B> {
        Choice::exactly(Convert::<A, B>::convert(&FnCat))
    }
}
