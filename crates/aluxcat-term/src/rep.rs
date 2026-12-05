use crate::{Term, TermCat, Typed};
use aluxcat_rep::{Alternatives, Fields};

impl<A, F> Fields<A, F> for TermCat {
    fn repr_fields(&self) -> Typed<A, F> {
        Typed::new(Term::Repr)
    }

    fn abst_fields(&self) -> Typed<F, A> {
        Typed::new(Term::Abst)
    }
}

impl<A, S> Alternatives<A, S> for TermCat {
    fn repr_alternative(&self) -> Typed<A, S> {
        Typed::new(Term::Repr)
    }

    fn abst_alternative(&self) -> Typed<S, A> {
        Typed::new(Term::Abst)
    }
}
