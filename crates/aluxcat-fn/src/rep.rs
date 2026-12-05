use crate::{FnCat, Function};
use alux_shape::{
    Product, Sum, Sum2, Sum3, Sum4, Sum5, Sum6, Sum7, Sum8, Sum9, Sum10, Sum11, Sum12, Sum13, Sum14, Sum15, Sum16,
};
use aluxcat_rep::{Alternatives, Fields};

/// A struct's fields as the category's product: `alux_shape::Product` answers them as a flat tuple
/// `(A, B, C)`, and the product nests to the right, `(A, (B, C))`. One field is itself.
pub trait Nest {
    /// The fields, nested.
    type Nested;

    /// Nests the fields.
    fn nest(self) -> Self::Nested;

    /// Flattens the nested fields.
    fn unnest(nested: Self::Nested) -> Self;
}

impl<A> Nest for (A,) {
    type Nested = A;

    fn nest(self) -> A {
        self.0
    }

    fn unnest(a: A) -> Self {
        (a,)
    }
}

/// States `Nest` for flat tuples from two fields up, each nesting its tail.
macro_rules! nest {
    ($a:ident, $b:ident) => {
        impl<$a, $b> Nest for ($a, $b) {
            type Nested = ($a, $b);

            fn nest(self) -> ($a, $b) {
                self
            }

            fn unnest(nested: ($a, $b)) -> Self {
                nested
            }
        }
    };
    ($head:ident, $($tail:ident),+) => {
        impl<$head, $($tail),+> Nest for ($head, $($tail),+) {
            type Nested = ($head, <($($tail,)+) as Nest>::Nested);

            #[allow(non_snake_case)]
            fn nest(self) -> Self::Nested {
                let ($head, $($tail),+) = self;
                ($head, ($($tail,)+).nest())
            }

            #[allow(non_snake_case)]
            fn unnest((head, tail): Self::Nested) -> Self {
                let ($($tail,)+) = <($($tail,)+) as Nest>::unnest(tail);
                (head, $($tail),+)
            }
        }
        nest!($($tail),+);
    };
}

nest!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P);

impl<A> Fields<A, <A::Fields as Nest>::Nested> for FnCat
where
    A: Product + 'static,
    A::Fields: Nest,
{
    fn repr_fields(&self) -> Function<A, <A::Fields as Nest>::Nested> {
        Function::new(|a: A| a.into_fields().nest())
    }

    fn abst_fields(&self) -> Function<<A::Fields as Nest>::Nested, A> {
        Function::new(|nested| A::from_fields(A::Fields::unnest(nested)))
    }
}

impl<A> Alternatives<A, <A::Alternatives as NestSum>::Nested> for FnCat
where
    A: Sum + 'static,
    A::Alternatives: NestSum,
{
    fn repr_alternative(&self) -> Function<A, <A::Alternatives as NestSum>::Nested> {
        Function::new(|a: A| a.into_alternative().nest())
    }

    fn abst_alternative(&self) -> Function<<A::Alternatives as NestSum>::Nested, A> {
        Function::new(|nested| A::from_alternative(A::Alternatives::unnest(nested)))
    }
}

/// An enum's alternatives as the category's coproduct: `alux_shape::Sum` answers them as one
/// `SumN`, and the coproduct nests to the right, `Sum2<A, Sum2<B, C>>`.
pub trait NestSum {
    /// The alternatives, nested.
    type Nested;

    /// Nests the alternative.
    fn nest(self) -> Self::Nested;

    /// Flattens the nested alternative.
    fn unnest(nested: Self::Nested) -> Self;
}

impl<A, B> NestSum for Sum2<A, B> {
    type Nested = Sum2<A, B>;

    fn nest(self) -> Sum2<A, B> {
        self
    }

    fn unnest(nested: Sum2<A, B>) -> Self {
        nested
    }
}

/// States `NestSum` for `SumN` from three alternatives up: the first, or the rest as `SumN-1`, whose
/// variants are this one's shifted by one.
macro_rules! nest_sum {
    ($sum:ident, $rest:ident; $head:ident; $($tail:ident => $shifted:ident),+) => {
        impl<$head, $($tail),+> NestSum for $sum<$head, $($tail),+> {
            type Nested = Sum2<$head, <$rest<$($tail),+> as NestSum>::Nested>;

            fn nest(self) -> Self::Nested {
                match self {
                    $sum::$head(value) => Sum2::A(value),
                    $($sum::$tail(value) => Sum2::B($rest::$shifted(value).nest()),)+
                }
            }

            fn unnest(nested: Self::Nested) -> Self {
                match nested {
                    Sum2::A(value) => $sum::$head(value),
                    Sum2::B(rest) => match <$rest<$($tail),+> as NestSum>::unnest(rest) {
                        $($rest::$shifted(value) => $sum::$tail(value),)+
                    },
                }
            }
        }
    };
}

nest_sum!(Sum3, Sum2; A; B => A, C => B);
nest_sum!(Sum4, Sum3; A; B => A, C => B, D => C);
nest_sum!(Sum5, Sum4; A; B => A, C => B, D => C, E => D);
nest_sum!(Sum6, Sum5; A; B => A, C => B, D => C, E => D, F => E);
nest_sum!(Sum7, Sum6; A; B => A, C => B, D => C, E => D, F => E, G => F);
nest_sum!(Sum8, Sum7; A; B => A, C => B, D => C, E => D, F => E, G => F, H => G);
nest_sum!(Sum9, Sum8; A; B => A, C => B, D => C, E => D, F => E, G => F, H => G, I => H);
nest_sum!(Sum10, Sum9; A; B => A, C => B, D => C, E => D, F => E, G => F, H => G, I => H, J => I);
nest_sum!(Sum11, Sum10; A; B => A, C => B, D => C, E => D, F => E, G => F, H => G, I => H, J => I, K => J);
nest_sum!(Sum12, Sum11; A; B => A, C => B, D => C, E => D, F => E, G => F, H => G, I => H, J => I, K => J, L => K);
nest_sum!(Sum13, Sum12; A; B => A, C => B, D => C, E => D, F => E, G => F, H => G, I => H, J => I, K => J, L => K, M => L);
nest_sum!(Sum14, Sum13; A; B => A, C => B, D => C, E => D, F => E, G => F, H => G, I => H, J => I, K => J, L => K, M => L, N => M);
nest_sum!(Sum15, Sum14; A; B => A, C => B, D => C, E => D, F => E, G => F, H => G, I => H, J => I, K => J, L => K, M => L, N => M, O => N);
nest_sum!(Sum16, Sum15; A; B => A, C => B, D => C, E => D, F => E, G => F, H => G, I => H, J => I, K => J, L => K, M => L, N => M, O => N, P => O);
