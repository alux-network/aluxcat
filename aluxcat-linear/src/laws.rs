use crate::{Jam, Scale, Unl, Unr, Zero};
use alux_ext::ext;
use alux_laws::laws;
use aluxcat_category::{Cartesian, Cocartesian, Compose, Denote, Fork, Identity, Inl, Inr};
use anyhow::{Result, ensure};
use core::fmt::Debug;
use core::ops::Mul;

/// States that the zero map answers one value, whatever it is given.
#[ext(name = ZeroLaws, defunc(via = laws))]
pub impl<This, A, B> This
where
    This: Zero<A, B> + Denote<A, B>,
    A: Clone + Debug,
    B: PartialEq + Debug,
{
    /// Holds that `zero` answers the same for any two inputs.
    fn zero_forgets_its_input(&self, input: &(A, A)) -> Result<()> {
        let (a, b) = input;
        let (left, right) = (self.denote(&self.zero(), a.clone()), self.denote(&self.zero(), b.clone()));
        ensure!(left == right, "zero answers {left:?} for {a:?} but {right:?} for {b:?}");
        Ok(())
    }
}

/// States that scaling composes by multiplying the scalars.
#[ext(name = ScaleLaws, defunc(via = laws))]
pub impl<This, S> This
where
    This: Scale<S> + Compose<S, S, S> + Denote<S, S>,
    S: Clone + Mul<Output = S> + PartialEq + Debug,
{
    /// Holds that `scale s ∘ scale t` is `scale (s * t)`.
    fn scaling_twice_scales_by_the_product(&self, input: &(S, S, S)) -> Result<()> {
        let (s, t, x) = input;
        let twice = self.compose(self.scale(s.clone()), self.scale(t.clone()));
        let once = self.scale(s.clone() * t.clone());
        let (got, want) = (self.denote(&twice, x.clone()), self.denote(&once, x.clone()));
        ensure!(got == want, "scale {s:?} ∘ scale {t:?} answers {got:?}, scale of the product {want:?}");
        Ok(())
    }
}

/// States that summing with zero changes nothing.
#[ext(name = JamLaws, defunc(via = laws))]
pub impl<This, A, P> This
where
    This: Jam<A> + Cartesian<Prod<A, A> = P> + Zero<A, A> + Identity<A> + Fork<A, A, A> + Compose<A, P, A>,
    This: Denote<A, A>,
    A: Clone + PartialEq + Debug,
{
    /// Holds that `jam ∘ (id △ zero)` is the identity.
    fn summing_with_zero_is_the_identity(&self, a: &A) -> Result<()> {
        let with_zero = self.compose(self.jam(), self.fork(self.id(), self.zero()));
        let got = self.denote(&with_zero, a.clone());
        ensure!(got == *a, "{a:?} summed with zero is {got:?}");
        Ok(())
    }
}

/// States that projecting an injected value onto its own alternative answers it.
#[ext(name = UnjectLaws, defunc(via = laws))]
pub impl<This, A, B> This
where
    This: Unl<A, B> + Unr<A, B> + Inl<A, B> + Inr<A, B> + Denote<A, A> + Denote<B, B>,
    This: Compose<A, <This as Cocartesian>::Coprod<A, B>, A>,
    This: Compose<B, <This as Cocartesian>::Coprod<A, B>, B>,
    A: Clone + PartialEq + Debug,
    B: Clone + PartialEq + Debug,
{
    /// Holds that `unl ∘ inl` and `unr ∘ inr` are the identity.
    fn projecting_an_injection_is_the_identity(&self, input: &(A, B)) -> Result<()> {
        let (a, b) = input;
        let left = self.denote(&self.compose(self.unl(), self.inl()), a.clone());
        ensure!(left == *a, "unl (inl {a:?}) is {left:?}");
        let right = self.denote(&self.compose(self.unr(), self.inr()), b.clone());
        ensure!(right == *b, "unr (inr {b:?}) is {right:?}");
        Ok(())
    }
}
