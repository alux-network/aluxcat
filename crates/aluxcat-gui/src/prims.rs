//! The primitives: no widgets.

use crate::{Gui, GuiCat, none};
use aluxcat_num::{
    Boolean, Conditional, Convert, Equality, Floating, Fractional, Integral, Logic, MinMax, Num, Order, RealFrac, Truth,
};
use aluxcat_rep::{Alternatives, Fields};

impl Boolean for GuiCat {
    type Bool = bool;
}

impl Truth for GuiCat {
    fn truth(&self, value: bool) -> bool {
        value
    }
}

impl<A> Conditional<A> for GuiCat {
    fn if_then_else(&self) -> Gui<(bool, (A, A)), A> {
        Gui::none()
    }
}

impl<A, F> Fields<A, F> for GuiCat {
    fn repr_fields(&self) -> Gui<A, F> {
        Gui::none()
    }

    fn abst_fields(&self) -> Gui<F, A> {
        Gui::none()
    }
}

impl<A, S> Alternatives<A, S> for GuiCat {
    fn repr_alternative(&self) -> Gui<A, S> {
        Gui::none()
    }

    fn abst_alternative(&self) -> Gui<S, A> {
        Gui::none()
    }
}

impl Logic for GuiCat {
    fn not(&self) -> Gui<bool, bool> {
        Gui::none()
    }

    fn and(&self) -> Gui<(bool, bool), bool> {
        Gui::none()
    }

    fn or(&self) -> Gui<(bool, bool), bool> {
        Gui::none()
    }

    fn xor(&self) -> Gui<(bool, bool), bool> {
        Gui::none()
    }
}

none!(Equality<A> { equal: (A, A) => bool, not_equal: (A, A) => bool });
none!(Order<A> {
    less_than: (A, A) => bool,
    greater_than: (A, A) => bool,
    less_or_equal: (A, A) => bool,
    greater_or_equal: (A, A) => bool,
});
none!(MinMax<A> { min: (A, A) => A, max: (A, A) => A });
none!(Num<A> { negate: A => A, add: (A, A) => A, sub: (A, A) => A, mul: (A, A) => A });
none!(Fractional<A> { recip: A => A, divide: (A, A) => A });
none!(Floating<A> { exp: A => A, log: A => A, sqrt: A => A, sin: A => A, cos: A => A });
none!(Integral<A> { quot: (A, A) => A, rem: (A, A) => A });
none!(RealFrac<A> { floor: A => A, ceiling: A => A, truncate: A => A });
none!(Convert<A, B> { convert: A => B });
