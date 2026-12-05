use crate::{Alternatives, Fields};
use alux_ext::ext;
use alux_laws::laws;
use aluxcat_category::{Compose, Denote};
use anyhow::{Result, ensure};
use core::fmt::Debug;

/// States that a value and its fields are isomorphic.
#[ext(name = FieldsLaws, defunc(via = laws))]
pub impl<This, A, F> This
where
    This: Fields<A, F> + Compose<A, F, A> + Compose<F, A, F> + Denote<A, A> + Denote<F, F>,
    A: Clone + PartialEq + Debug,
    F: Clone + PartialEq + Debug,
{
    /// Holds that `abst_fields ∘ repr_fields` is the identity on values.
    fn a_value_is_made_back_from_its_fields(&self, a: &A) -> Result<()> {
        let round = self.compose(self.abst_fields(), self.repr_fields());
        let got = self.denote(&round, a.clone());
        ensure!(got == *a, "{a:?} made back from its fields is {got:?}");
        Ok(())
    }

    /// Holds that `repr_fields ∘ abst_fields` is the identity on fields.
    fn fields_are_taken_back_from_their_value(&self, f: &F) -> Result<()> {
        let round = self.compose(self.repr_fields(), self.abst_fields());
        let got = self.denote(&round, f.clone());
        ensure!(got == *f, "{f:?} taken back from its value is {got:?}");
        Ok(())
    }
}

/// States that a value and its alternative are isomorphic.
#[ext(name = AlternativesLaws, defunc(via = laws))]
pub impl<This, A, S> This
where
    This: Alternatives<A, S> + Compose<A, S, A> + Compose<S, A, S> + Denote<A, A> + Denote<S, S>,
    A: Clone + PartialEq + Debug,
    S: Clone + PartialEq + Debug,
{
    /// Holds that `abst_alternative ∘ repr_alternative` is the identity on values.
    fn a_value_is_made_back_from_its_alternative(&self, a: &A) -> Result<()> {
        let round = self.compose(self.abst_alternative(), self.repr_alternative());
        let got = self.denote(&round, a.clone());
        ensure!(got == *a, "{a:?} made back from its alternative is {got:?}");
        Ok(())
    }

    /// Holds that `repr_alternative ∘ abst_alternative` is the identity on alternatives.
    fn an_alternative_is_taken_back_from_its_value(&self, s: &S) -> Result<()> {
        let round = self.compose(self.repr_alternative(), self.abst_alternative());
        let got = self.denote(&round, s.clone());
        ensure!(got == *s, "{s:?} taken back from its value is {got:?}");
        Ok(())
    }
}
