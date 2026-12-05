use crate::{Indexed, Project, Tabulate};
use alux_ext::ext;
use alux_laws::laws;
use aluxcat_category::{Category, Compose, Denote};
use anyhow::{Result, ensure};
use core::fmt::Debug;

/// States that the projections take a tabulation of `N` apart, and that an array is its projections.
#[ext(name = ArrayLaws, defunc(via = laws))]
pub impl<This, A, B, R, const N: usize> This
where
    This: Tabulate<A, B, N> + Project<B, N> + Indexed<Arr<B, N> = R> + Tabulate<R, B, N>,
    This: Compose<A, R, B> + Denote<A, B> + Denote<R, R>,
    <This as Category>::Hom<A, B>: Clone,
    A: Clone,
    B: PartialEq + Debug,
    R: Clone + PartialEq + Debug,
{
    /// Holds that `at i ∘ [f₀, …]` is `fᵢ`.
    ///
    /// # Errors
    ///
    /// Names the first index whose projection answers otherwise.
    fn a_projection_takes_a_tabulation_apart(&self, input: &([<This as Category>::Hom<A, B>; N], A)) -> Result<()> {
        let (fs, a) = input;
        for (index, f) in fs.iter().enumerate() {
            let at = self.compose(self.project(index), self.tabulate(fs.clone()));
            let (got, want) = (self.denote(&at, a.clone()), self.denote(f, a.clone()));
            ensure!(got == want, "at {index} of the tabulation answers {got:?}, its morphism {want:?}");
        }
        Ok(())
    }

    /// Holds that `[at 0, …, at N-1]` is the identity.
    ///
    /// # Errors
    ///
    /// Names the array the tabulation answers otherwise for.
    fn an_array_is_its_projections(&self, r: &R) -> Result<()> {
        let projections: [<This as Category>::Hom<R, B>; N] = core::array::from_fn(|index| self.project(index));
        let got = self.denote(&self.tabulate(projections), r.clone());
        ensure!(got == *r, "the tabulation of the projections answers {got:?} for {r:?}");
        Ok(())
    }
}
