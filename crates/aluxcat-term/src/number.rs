use crate::{Prim, Term, TermCat, Typed};
use aluxcat_num::{
    Boolean, Conditional, Convert, Equality, Floating, Fractional, Integral, Logic, MinMax, Num, Order, RealFrac, Truth,
};

fn prim<A, B>(prim: Prim) -> Typed<A, B> {
    Typed::new(Term::Prim(prim))
}

impl Boolean for TermCat {
    type Bool = bool;
}

impl Truth for TermCat {
    fn truth(&self, value: bool) -> bool {
        value
    }
}

impl Logic for TermCat {
    fn not(&self) -> Typed<bool, bool> {
        prim(Prim::Not)
    }

    fn and(&self) -> Typed<(bool, bool), bool> {
        prim(Prim::And)
    }

    fn or(&self) -> Typed<(bool, bool), bool> {
        prim(Prim::Or)
    }

    fn xor(&self) -> Typed<(bool, bool), bool> {
        prim(Prim::Xor)
    }
}

impl<A> Conditional<A> for TermCat {
    fn if_then_else(&self) -> Typed<(bool, (A, A)), A> {
        prim(Prim::If)
    }
}

impl<A> Equality<A> for TermCat {
    fn equal(&self) -> Typed<(A, A), bool> {
        prim(Prim::Equal)
    }

    fn not_equal(&self) -> Typed<(A, A), bool> {
        prim(Prim::NotEqual)
    }
}

impl<A> Order<A> for TermCat {
    fn less_than(&self) -> Typed<(A, A), bool> {
        prim(Prim::LessThan)
    }

    fn greater_than(&self) -> Typed<(A, A), bool> {
        prim(Prim::GreaterThan)
    }

    fn less_or_equal(&self) -> Typed<(A, A), bool> {
        prim(Prim::LessOrEqual)
    }

    fn greater_or_equal(&self) -> Typed<(A, A), bool> {
        prim(Prim::GreaterOrEqual)
    }
}

impl<A> Num<A> for TermCat {
    fn negate(&self) -> Typed<A, A> {
        prim(Prim::Negate)
    }

    fn add(&self) -> Typed<(A, A), A> {
        prim(Prim::Add)
    }

    fn sub(&self) -> Typed<(A, A), A> {
        prim(Prim::Sub)
    }

    fn mul(&self) -> Typed<(A, A), A> {
        prim(Prim::Mul)
    }
}

impl<A> Fractional<A> for TermCat {
    fn recip(&self) -> Typed<A, A> {
        prim(Prim::Recip)
    }

    fn divide(&self) -> Typed<(A, A), A> {
        prim(Prim::Divide)
    }
}

impl<A> Floating<A> for TermCat {
    fn exp(&self) -> Typed<A, A> {
        prim(Prim::Exp)
    }

    fn log(&self) -> Typed<A, A> {
        prim(Prim::Log)
    }

    fn sqrt(&self) -> Typed<A, A> {
        prim(Prim::Sqrt)
    }

    fn sin(&self) -> Typed<A, A> {
        prim(Prim::Sin)
    }

    fn cos(&self) -> Typed<A, A> {
        prim(Prim::Cos)
    }
}

impl<A> MinMax<A> for TermCat {
    fn min(&self) -> Typed<(A, A), A> {
        prim(Prim::Min)
    }

    fn max(&self) -> Typed<(A, A), A> {
        prim(Prim::Max)
    }
}

impl<A> Integral<A> for TermCat {
    fn quot(&self) -> Typed<(A, A), A> {
        prim(Prim::Quot)
    }

    fn rem(&self) -> Typed<(A, A), A> {
        prim(Prim::Rem)
    }
}

impl<A> RealFrac<A> for TermCat {
    fn floor(&self) -> Typed<A, A> {
        prim(Prim::Floor)
    }

    fn ceiling(&self) -> Typed<A, A> {
        prim(Prim::Ceiling)
    }

    fn truncate(&self) -> Typed<A, A> {
        prim(Prim::Truncate)
    }
}

impl<A, B> Convert<A, B> for TermCat {
    fn convert(&self) -> Typed<A, B> {
        prim(Prim::Convert)
    }
}
