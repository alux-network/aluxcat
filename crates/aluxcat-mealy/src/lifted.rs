//! The stateless primitives: each runs the function `FnCat` states for it, step by step.

use crate::{Mealy, MealyCat};
use alux_shape::Sum2;
use aluxcat_category::{Constant, Distl, Distr, Exl, Exr, Identity, Inl, Inr, It};
use aluxcat_fn::FnCat;
use aluxcat_num::{
    Boolean, Conditional, Convert, Equality, Floating, Fractional, Integral, Logic, MinMax, Num, Order, RealFrac, Truth,
};
use aluxcat_rep::{Alternatives, Fields};

impl Boolean for MealyCat {
    type Bool = bool;
}

impl Truth for MealyCat {
    fn truth(&self, value: bool) -> bool {
        value
    }
}

impl<A, B> Constant<A, B> for MealyCat
where
    A: 'static,
    B: Clone + 'static,
{
    fn constant(&self, b: B) -> Mealy<A, B> {
        Mealy::pure(FnCat.constant(b))
    }
}

impl<A> Identity<A> for MealyCat
where
    A: 'static,
{
    fn id(&self) -> Mealy<A, A> {
        Mealy::pure(Identity::<A>::id(&FnCat))
    }
}

impl<A, B> Exl<A, B> for MealyCat
where
    A: 'static,
    B: 'static,
{
    fn exl(&self) -> Mealy<(A, B), A> {
        Mealy::pure(Exl::<A, B>::exl(&FnCat))
    }
}

impl<A, B> Exr<A, B> for MealyCat
where
    A: 'static,
    B: 'static,
{
    fn exr(&self) -> Mealy<(A, B), B> {
        Mealy::pure(Exr::<A, B>::exr(&FnCat))
    }
}

impl<A> It<A> for MealyCat
where
    A: 'static,
{
    fn it(&self) -> Mealy<A, ()> {
        Mealy::pure(It::<A>::it(&FnCat))
    }
}

impl<A, B> Inl<A, B> for MealyCat
where
    A: 'static,
    B: 'static,
{
    fn inl(&self) -> Mealy<A, Sum2<A, B>> {
        Mealy::pure(Inl::<A, B>::inl(&FnCat))
    }
}

impl<A, B> Inr<A, B> for MealyCat
where
    A: 'static,
    B: 'static,
{
    fn inr(&self) -> Mealy<B, Sum2<A, B>> {
        Mealy::pure(Inr::<A, B>::inr(&FnCat))
    }
}

impl<A, U, V> Distl<A, U, V> for MealyCat
where
    A: 'static,
    U: 'static,
    V: 'static,
{
    fn distl(&self) -> Mealy<(A, Sum2<U, V>), Sum2<(A, U), (A, V)>> {
        Mealy::pure(Distl::<A, U, V>::distl(&FnCat))
    }
}

impl<U, V, B> Distr<U, V, B> for MealyCat
where
    U: 'static,
    V: 'static,
    B: 'static,
{
    fn distr(&self) -> Mealy<(Sum2<U, V>, B), Sum2<(U, B), (V, B)>> {
        Mealy::pure(Distr::<U, V, B>::distr(&FnCat))
    }
}

impl Logic for MealyCat {
    fn not(&self) -> Mealy<bool, bool> {
        Mealy::pure(FnCat.not())
    }

    fn and(&self) -> Mealy<(bool, bool), bool> {
        Mealy::pure(FnCat.and())
    }

    fn or(&self) -> Mealy<(bool, bool), bool> {
        Mealy::pure(FnCat.or())
    }

    fn xor(&self) -> Mealy<(bool, bool), bool> {
        Mealy::pure(FnCat.xor())
    }
}

impl<A> Conditional<A> for MealyCat
where
    FnCat: Conditional<A>,
    A: 'static,
{
    fn if_then_else(&self) -> Mealy<(bool, (A, A)), A> {
        Mealy::pure(Conditional::<A>::if_then_else(&FnCat))
    }
}

impl<A> Equality<A> for MealyCat
where
    FnCat: Equality<A>,
    A: 'static,
{
    fn equal(&self) -> Mealy<(A, A), bool> {
        Mealy::pure(Equality::<A>::equal(&FnCat))
    }

    fn not_equal(&self) -> Mealy<(A, A), bool> {
        Mealy::pure(Equality::<A>::not_equal(&FnCat))
    }
}

impl<A> Order<A> for MealyCat
where
    FnCat: Order<A>,
    A: 'static,
{
    fn less_than(&self) -> Mealy<(A, A), bool> {
        Mealy::pure(Order::<A>::less_than(&FnCat))
    }

    fn greater_than(&self) -> Mealy<(A, A), bool> {
        Mealy::pure(Order::<A>::greater_than(&FnCat))
    }

    fn less_or_equal(&self) -> Mealy<(A, A), bool> {
        Mealy::pure(Order::<A>::less_or_equal(&FnCat))
    }

    fn greater_or_equal(&self) -> Mealy<(A, A), bool> {
        Mealy::pure(Order::<A>::greater_or_equal(&FnCat))
    }
}

impl<A> MinMax<A> for MealyCat
where
    FnCat: MinMax<A>,
    A: 'static,
{
    fn min(&self) -> Mealy<(A, A), A> {
        Mealy::pure(MinMax::<A>::min(&FnCat))
    }

    fn max(&self) -> Mealy<(A, A), A> {
        Mealy::pure(MinMax::<A>::max(&FnCat))
    }
}

impl<A> Num<A> for MealyCat
where
    FnCat: Num<A>,
    A: 'static,
{
    fn negate(&self) -> Mealy<A, A> {
        Mealy::pure(Num::<A>::negate(&FnCat))
    }

    fn add(&self) -> Mealy<(A, A), A> {
        Mealy::pure(Num::<A>::add(&FnCat))
    }

    fn sub(&self) -> Mealy<(A, A), A> {
        Mealy::pure(Num::<A>::sub(&FnCat))
    }

    fn mul(&self) -> Mealy<(A, A), A> {
        Mealy::pure(Num::<A>::mul(&FnCat))
    }
}

impl<A> Fractional<A> for MealyCat
where
    FnCat: Fractional<A>,
    A: 'static,
{
    fn recip(&self) -> Mealy<A, A> {
        Mealy::pure(Fractional::<A>::recip(&FnCat))
    }

    fn divide(&self) -> Mealy<(A, A), A> {
        Mealy::pure(Fractional::<A>::divide(&FnCat))
    }
}

impl<A> Floating<A> for MealyCat
where
    FnCat: Floating<A>,
    A: 'static,
{
    fn exp(&self) -> Mealy<A, A> {
        Mealy::pure(Floating::<A>::exp(&FnCat))
    }

    fn log(&self) -> Mealy<A, A> {
        Mealy::pure(Floating::<A>::log(&FnCat))
    }

    fn sqrt(&self) -> Mealy<A, A> {
        Mealy::pure(Floating::<A>::sqrt(&FnCat))
    }

    fn sin(&self) -> Mealy<A, A> {
        Mealy::pure(Floating::<A>::sin(&FnCat))
    }

    fn cos(&self) -> Mealy<A, A> {
        Mealy::pure(Floating::<A>::cos(&FnCat))
    }
}

impl<A, F> Fields<A, F> for MealyCat
where
    FnCat: Fields<A, F>,
    A: 'static,
    F: 'static,
{
    fn repr_fields(&self) -> Mealy<A, F> {
        Mealy::pure(Fields::<A, F>::repr_fields(&FnCat))
    }

    fn abst_fields(&self) -> Mealy<F, A> {
        Mealy::pure(Fields::<A, F>::abst_fields(&FnCat))
    }
}

impl<A, S> Alternatives<A, S> for MealyCat
where
    FnCat: Alternatives<A, S>,
    A: 'static,
    S: 'static,
{
    fn repr_alternative(&self) -> Mealy<A, S> {
        Mealy::pure(Alternatives::<A, S>::repr_alternative(&FnCat))
    }

    fn abst_alternative(&self) -> Mealy<S, A> {
        Mealy::pure(Alternatives::<A, S>::abst_alternative(&FnCat))
    }
}

impl<A> Integral<A> for MealyCat
where
    FnCat: Integral<A>,
    A: 'static,
{
    fn quot(&self) -> Mealy<(A, A), A> {
        Mealy::pure(Integral::<A>::quot(&FnCat))
    }

    fn rem(&self) -> Mealy<(A, A), A> {
        Mealy::pure(Integral::<A>::rem(&FnCat))
    }
}

impl<A> RealFrac<A> for MealyCat
where
    FnCat: RealFrac<A>,
    A: 'static,
{
    fn floor(&self) -> Mealy<A, A> {
        Mealy::pure(RealFrac::<A>::floor(&FnCat))
    }

    fn ceiling(&self) -> Mealy<A, A> {
        Mealy::pure(RealFrac::<A>::ceiling(&FnCat))
    }

    fn truncate(&self) -> Mealy<A, A> {
        Mealy::pure(RealFrac::<A>::truncate(&FnCat))
    }
}

impl<A, B> Convert<A, B> for MealyCat
where
    FnCat: Convert<A, B>,
    A: 'static,
    B: 'static,
{
    fn convert(&self) -> Mealy<A, B> {
        Mealy::pure(Convert::<A, B>::convert(&FnCat))
    }
}
