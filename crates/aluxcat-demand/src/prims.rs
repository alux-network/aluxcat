//! The primitives: strict in all of their input, except where they choose.

use crate::{Demand, DemandCat, Needs, strict};
use aluxcat_num::{
    Boolean, Conditional, Convert, Equality, Floating, Fractional, Integral, Logic, MinMax, Num, Order, RealFrac, Truth,
};
use aluxcat_rep::{Alternatives, Fields};

impl Boolean for DemandCat {
    type Bool = bool;
}

impl Truth for DemandCat {
    fn truth(&self, value: bool) -> bool {
        value
    }
}

impl<A> Conditional<A> for DemandCat {
    /// The condition, and of both alternatives what the output needs, since either may be chosen.
    fn if_then_else(&self) -> Needs<(bool, (A, A)), A> {
        Needs::new(|d| {
            if d == Demand::Nothing { Demand::Nothing } else { Demand::pair(Demand::All, Demand::pair(d.clone(), d)) }
        })
    }
}

impl<A, F> Fields<A, F> for DemandCat {
    /// A struct is needed as its fields are.
    fn repr_fields(&self) -> Needs<A, F> {
        Needs::new(|d| d)
    }

    fn abst_fields(&self) -> Needs<F, A> {
        Needs::new(|d| d)
    }
}

impl<A, S> Alternatives<A, S> for DemandCat {
    /// An enum is needed as its alternative is.
    fn repr_alternative(&self) -> Needs<A, S> {
        Needs::new(|d| d)
    }

    fn abst_alternative(&self) -> Needs<S, A> {
        Needs::new(|d| d)
    }
}

/// States a capability whose every operation is strict.
macro_rules! strict_all {
    ($trait:ident < $($p:ident),* > { $($op:ident : $from:ty => $to:ty),+ $(,)? }) => {
        impl<$($p),*> $trait<$($p),*> for DemandCat {
            $(fn $op(&self) -> Needs<$from, $to> { strict() })+
        }
    };
}

impl Logic for DemandCat {
    fn not(&self) -> Needs<bool, bool> {
        strict()
    }

    fn and(&self) -> Needs<(bool, bool), bool> {
        strict()
    }

    fn or(&self) -> Needs<(bool, bool), bool> {
        strict()
    }

    fn xor(&self) -> Needs<(bool, bool), bool> {
        strict()
    }
}

strict_all!(Equality<A> { equal: (A, A) => bool, not_equal: (A, A) => bool });
strict_all!(Order<A> {
    less_than: (A, A) => bool,
    greater_than: (A, A) => bool,
    less_or_equal: (A, A) => bool,
    greater_or_equal: (A, A) => bool,
});
strict_all!(MinMax<A> { min: (A, A) => A, max: (A, A) => A });
strict_all!(Num<A> { negate: A => A, add: (A, A) => A, sub: (A, A) => A, mul: (A, A) => A });
strict_all!(Fractional<A> { recip: A => A, divide: (A, A) => A });
strict_all!(Floating<A> { exp: A => A, log: A => A, sqrt: A => A, sin: A => A, cos: A => A });
strict_all!(Integral<A> { quot: (A, A) => A, rem: (A, A) => A });
strict_all!(RealFrac<A> { floor: A => A, ceiling: A => A, truncate: A => A });
strict_all!(Convert<A, B> { convert: A => B });
