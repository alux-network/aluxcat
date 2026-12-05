use crate::{Term, TermCat, Typed};
use aluxcat_array::{Indexed, Project, Tabulate};

impl Indexed for TermCat {
    type Arr<A, const N: usize> = [A; N];
}

impl<A, const N: usize> Project<A, N> for TermCat {
    fn project(&self, index: usize) -> Typed<[A; N], A> {
        Typed::new(Term::Project(index))
    }
}

impl<A, B, const N: usize> Tabulate<A, B, N> for TermCat {
    fn tabulate(&self, fs: [Typed<A, B>; N]) -> Typed<A, [B; N]> {
        Typed::new(Term::Tabulate(fs.into_iter().map(Typed::into_term).collect()))
    }
}
