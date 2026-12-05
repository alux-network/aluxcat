//! The primitives of `K`, each one link.

use crate::{Chain, ChainCat, lift};
use aluxcat_category::Cartesian;
use aluxcat_num::{
    Boolean, Conditional, Convert, Equality, Floating, Fractional, Integral, Logic, MinMax, Num, Order, RealFrac, Truth,
};
use aluxcat_rep::{Alternatives, Fields};

impl<K> Boolean for ChainCat<K>
where
    K: Boolean,
{
    type Bool = K::Bool;
}

impl<K> Truth for ChainCat<K>
where
    K: Truth,
{
    fn truth(&self, value: bool) -> K::Bool {
        self.0.truth(value)
    }
}

impl<K> Logic for ChainCat<K>
where
    K: Logic + Cartesian,
{
    fn not(&self) -> Self::Hom<Self::Bool, Self::Bool> {
        Chain::pure("not", self.0.not())
    }

    fn and(&self) -> Self::Hom<Self::Prod<Self::Bool, Self::Bool>, Self::Bool> {
        Chain::pure("and", self.0.and())
    }

    fn or(&self) -> Self::Hom<Self::Prod<Self::Bool, Self::Bool>, Self::Bool> {
        Chain::pure("or", self.0.or())
    }

    fn xor(&self) -> Self::Hom<Self::Prod<Self::Bool, Self::Bool>, Self::Bool> {
        Chain::pure("xor", self.0.xor())
    }
}

lift!(Conditional<A> { if_then_else: Self::Prod<Self::Bool, Self::Prod<A, A>> => A });
lift!(Equality<A> { equal: Self::Prod<A, A> => Self::Bool, not_equal: Self::Prod<A, A> => Self::Bool });
lift!(Order<A> {
    less_than: Self::Prod<A, A> => Self::Bool,
    greater_than: Self::Prod<A, A> => Self::Bool,
    less_or_equal: Self::Prod<A, A> => Self::Bool,
    greater_or_equal: Self::Prod<A, A> => Self::Bool,
});
lift!(MinMax<A> { min: Self::Prod<A, A> => A, max: Self::Prod<A, A> => A });
lift!(Num<A> { negate: A => A, add: Self::Prod<A, A> => A, sub: Self::Prod<A, A> => A, mul: Self::Prod<A, A> => A });
lift!(Fractional<A> { recip: A => A, divide: Self::Prod<A, A> => A });
lift!(Floating<A> { exp: A => A, log: A => A, sqrt: A => A, sin: A => A, cos: A => A });
lift!(Integral<A> { quot: Self::Prod<A, A> => A, rem: Self::Prod<A, A> => A });
lift!(RealFrac<A> { floor: A => A, ceiling: A => A, truncate: A => A });
lift!(Convert<A, B> { convert: A => B });
lift!(Fields<A, F> { repr_fields: A => F, abst_fields: F => A });
lift!(Alternatives<A, S> { repr_alternative: A => S, abst_alternative: S => A });
