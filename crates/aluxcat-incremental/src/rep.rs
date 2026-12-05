//! Structs as their fields and enums as their alternatives: a struct changes by its fields'
//! changes, and an enum by a change of the alternative it holds or a switch to another.

use crate::{Change, Choice, Inc, IncCat};
use alux_shape::{
    Product, Sum, Sum2, Sum3, Sum4, Sum5, Sum6, Sum7, Sum8, Sum9, Sum10, Sum11, Sum12, Sum13, Sum14, Sum15,
};
use aluxcat_fn::Nest;
use aluxcat_rep::{Alternatives, Fields};
use std::rc::Rc;

/// A struct's change is a struct of its fields' changes, taken apart and made as its value is.
impl<A> Fields<A, <A::Fields as Nest>::Nested> for IncCat
where
    A: Product + 'static,
    A::Fields: Nest,
{
    fn repr_fields(&self) -> Inc<A, <A::Fields as Nest>::Nested> {
        Inc::new(|a: A| (a.into_fields().nest(), Rc::new(|da: A| da.into_fields().nest())))
    }

    fn abst_fields(&self) -> Inc<<A::Fields as Nest>::Nested, A> {
        Inc::new(|f| (A::from_fields(A::Fields::unnest(f)), Rc::new(|df| A::from_fields(A::Fields::unnest(df)))))
    }
}

/// An enum's change is an enum: a change of the alternative it holds, or another alternative,
/// switched to. A kept alternative's change comes back as that alternative with nothing changed.
impl<A> Alternatives<A, <A::Alternatives as NestChoice>::Nested> for IncCat
where
    A: Sum + 'static,
    A::Alternatives: NestChoice,
    <A::Alternatives as NestChoice>::Nested: Change + 'static,
{
    fn repr_alternative(&self) -> Inc<A, <A::Alternatives as NestChoice>::Nested> {
        Inc::new(|a: A| (a.into_alternative().nest(), Rc::new(|da: A| da.into_alternative().nest())))
    }

    fn abst_alternative(&self) -> Inc<<A::Alternatives as NestChoice>::Nested, A> {
        Inc::new(|s: <A::Alternatives as NestChoice>::Nested| {
            let held = s.clone();
            let propagate = Rc::new(move |ds: <A::Alternatives as NestChoice>::Nested| {
                let explicit = Change::between(held.clone(), held.clone().apply(ds));
                A::from_alternative(A::Alternatives::unnest(explicit))
            });
            (A::from_alternative(A::Alternatives::unnest(s)), propagate as Rc<dyn Fn(_) -> A>)
        })
    }
}

/// An enum's alternatives as [`Choice`]s nested to the right, `Choice<A, Choice<B, C>>`.
pub trait NestChoice {
    /// The alternatives, nested.
    type Nested;

    /// Nests the alternative.
    fn nest(self) -> Self::Nested;

    /// Flattens the nested alternative, which holds one.
    fn unnest(nested: Self::Nested) -> Self;
}

impl<A, B> NestChoice for Sum2<A, B> {
    type Nested = Choice<A, B>;

    fn nest(self) -> Choice<A, B> {
        match self {
            Sum2::A(a) => Choice::Left(a),
            Sum2::B(b) => Choice::Right(b),
        }
    }

    fn unnest(nested: Choice<A, B>) -> Self {
        match nested {
            Choice::Left(a) => Sum2::A(a),
            Choice::Right(b) => Sum2::B(b),
            Choice::Same => unreachable!("a value holds an alternative; `Same` is only a change"),
        }
    }
}

/// States `NestChoice` for `SumN` from three alternatives up: the first, or the rest as `SumN-1`.
macro_rules! nest_choice {
    ($sum:ident, $rest:ident; $head:ident; $($tail:ident => $shifted:ident),+) => {
        impl<$head, $($tail),+> NestChoice for $sum<$head, $($tail),+> {
            type Nested = Choice<$head, <$rest<$($tail),+> as NestChoice>::Nested>;

            fn nest(self) -> Self::Nested {
                match self {
                    $sum::$head(value) => Choice::Left(value),
                    $($sum::$tail(value) => Choice::Right($rest::$shifted(value).nest()),)+
                }
            }

            fn unnest(nested: Self::Nested) -> Self {
                match nested {
                    Choice::Left(value) => $sum::$head(value),
                    Choice::Right(rest) => match <$rest<$($tail),+> as NestChoice>::unnest(rest) {
                        $($rest::$shifted(value) => $sum::$tail(value),)+
                    },
                    Choice::Same => unreachable!("a value holds an alternative; `Same` is only a change"),
                }
            }
        }
    };
}

nest_choice!(Sum3, Sum2; A; B => A, C => B);
nest_choice!(Sum4, Sum3; A; B => A, C => B, D => C);
nest_choice!(Sum5, Sum4; A; B => A, C => B, D => C, E => D);
nest_choice!(Sum6, Sum5; A; B => A, C => B, D => C, E => D, F => E);
nest_choice!(Sum7, Sum6; A; B => A, C => B, D => C, E => D, F => E, G => F);
nest_choice!(Sum8, Sum7; A; B => A, C => B, D => C, E => D, F => E, G => F, H => G);
nest_choice!(Sum9, Sum8; A; B => A, C => B, D => C, E => D, F => E, G => F, H => G, I => H);
nest_choice!(Sum10, Sum9; A; B => A, C => B, D => C, E => D, F => E, G => F, H => G, I => H, J => I);
nest_choice!(Sum11, Sum10; A; B => A, C => B, D => C, E => D, F => E, G => F, H => G, I => H, J => I, K => J);
nest_choice!(Sum12, Sum11; A; B => A, C => B, D => C, E => D, F => E, G => F, H => G, I => H, J => I, K => J, L => K);
nest_choice!(Sum13, Sum12; A; B => A, C => B, D => C, E => D, F => E, G => F, H => G, I => H, J => I, K => J, L => K, M => L);
nest_choice!(Sum14, Sum13; A; B => A, C => B, D => C, E => D, F => E, G => F, H => G, I => H, J => I, K => J, L => K, M => L, N => M);
nest_choice!(Sum15, Sum14; A; B => A, C => B, D => C, E => D, F => E, G => F, H => G, I => H, J => I, K => J, L => K, M => L, N => M, O => N);
