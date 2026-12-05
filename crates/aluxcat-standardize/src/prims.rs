//! The primitives, each the stack machine's operation on standard forms.

use crate::{StdCat, StdFn};
use aluxcat_num::{
    Boolean, Conditional, Convert, Equality, Floating, Fractional, Integral, Logic, MinMax, Num, Order, RealFrac, Truth,
};
use aluxcat_stack::StackCat;

impl Boolean for StdCat {
    type Bool = bool;
}

impl Truth for StdCat {
    fn truth(&self, value: bool) -> bool {
        value
    }
}

/// States a capability whose every operation is the stack machine's.
macro_rules! lift {
    ($trait:ident < $($p:ident),* > { $($op:ident : $from:ty => $to:ty),+ $(,)? }) => {
        impl<$($p),*> $trait<$($p),*> for StdCat
        where
            StackCat: $trait<$($p),*>,
        {
            $(fn $op(&self) -> StdFn<$from, $to> {
                StdFn::from_program(&StackCat.$op())
            })+
        }
    };
}

impl Logic for StdCat {
    fn not(&self) -> StdFn<bool, bool> {
        StdFn::from_program(&StackCat.not())
    }

    fn and(&self) -> StdFn<(bool, bool), bool> {
        StdFn::from_program(&StackCat.and())
    }

    fn or(&self) -> StdFn<(bool, bool), bool> {
        StdFn::from_program(&StackCat.or())
    }

    fn xor(&self) -> StdFn<(bool, bool), bool> {
        StdFn::from_program(&StackCat.xor())
    }
}

lift!(Conditional<A> { if_then_else: (bool, (A, A)) => A });
lift!(Equality<A> { equal: (A, A) => bool, not_equal: (A, A) => bool });
lift!(Order<A> {
    less_than: (A, A) => bool,
    greater_than: (A, A) => bool,
    less_or_equal: (A, A) => bool,
    greater_or_equal: (A, A) => bool,
});
lift!(MinMax<A> { min: (A, A) => A, max: (A, A) => A });
lift!(Num<A> { negate: A => A, add: (A, A) => A, sub: (A, A) => A, mul: (A, A) => A });
lift!(Fractional<A> { recip: A => A, divide: (A, A) => A });
lift!(Floating<A> { exp: A => A, log: A => A, sqrt: A => A, sin: A => A, cos: A => A });
lift!(Integral<A> { quot: (A, A) => A, rem: (A, A) => A });
lift!(RealFrac<A> { floor: A => A, ceiling: A => A, truncate: A => A });
lift!(Convert<A, B> { convert: A => B });
