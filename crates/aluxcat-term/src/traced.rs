use crate::{Term, TermCat, Typed};
use aluxcat_traced::{Delay, Feedback};
use core::fmt::Debug;

impl<A> Delay<A> for TermCat
where
    A: Debug,
{
    fn delay(&self, initial: A) -> Typed<A, A> {
        Typed::new(Term::Delay(format!("{initial:?}")))
    }
}

impl<A, B, C> Feedback<A, B, C> for TermCat
where
    C: Debug,
{
    fn feedback(&self, initial: C, f: Typed<(A, C), (B, C)>) -> Typed<A, B> {
        Typed::new(Term::Feedback(format!("{initial:?}"), Box::new(f.into_term())))
    }
}
