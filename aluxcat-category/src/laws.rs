use crate::{
    Apply, Cartesian, CartesianExt as _, Category, Closed, ClosedExt as _, Cocartesian, Compose, Constant, Curry,
    Denote, Distl, Exl, Exr, Fork, Identity, Inl, Inr, It, Join, Terminal,
};
use alux_ext::ext;
use alux_laws::laws;
use anyhow::{Result, ensure};
use core::fmt::Debug;

/// States that the identity is neutral on either side of composition.
#[ext(name = IdentityLaws, defunc(via = laws))]
pub impl<This, A, B> This
where
    This: Identity<A> + Identity<B> + Compose<A, A, B> + Compose<A, B, B> + Denote<A, B>,
    <This as Category>::Hom<A, B>: Clone,
    A: Clone,
    B: PartialEq + Debug,
{
    /// Holds that `id ∘ f` is `f`.
    fn identity_is_left_neutral(&self, input: &(<This as Category>::Hom<A, B>, A)) -> Result<()> {
        let (f, a) = input;
        let composed = self.compose(self.id(), f.clone());
        let (got, want) = (self.denote(&composed, a.clone()), self.denote(f, a.clone()));
        ensure!(got == want, "id ∘ f answers {got:?}, f answers {want:?}");
        Ok(())
    }

    /// Holds that `f ∘ id` is `f`.
    fn identity_is_right_neutral(&self, input: &(<This as Category>::Hom<A, B>, A)) -> Result<()> {
        let (f, a) = input;
        let composed = self.compose(f.clone(), self.id());
        let (got, want) = (self.denote(&composed, a.clone()), self.denote(f, a.clone()));
        ensure!(got == want, "f ∘ id answers {got:?}, f answers {want:?}");
        Ok(())
    }
}

/// States that composition is associative.
#[ext(name = CompositionLaws, defunc(via = laws))]
pub impl<This, A, B, C, D> This
where
    This: Compose<A, B, C> + Compose<A, C, D> + Compose<B, C, D> + Compose<A, B, D> + Denote<A, D>,
    <This as Category>::Hom<A, B>: Clone,
    <This as Category>::Hom<B, C>: Clone,
    <This as Category>::Hom<C, D>: Clone,
    A: Clone,
    D: PartialEq + Debug,
{
    /// Holds that `h ∘ (g ∘ f)` is `(h ∘ g) ∘ f`.
    fn composition_is_associative(
        &self,
        input: &(<This as Category>::Hom<A, B>, <This as Category>::Hom<B, C>, <This as Category>::Hom<C, D>, A),
    ) -> Result<()> {
        let (f, g, h, a) = input;
        let right = self.compose(h.clone(), self.compose(g.clone(), f.clone()));
        let left = self.compose(self.compose(h.clone(), g.clone()), f.clone());
        let (got, want) = (self.denote(&right, a.clone()), self.denote(&left, a.clone()));
        ensure!(got == want, "h ∘ (g ∘ f) answers {got:?}, (h ∘ g) ∘ f answers {want:?}");
        Ok(())
    }
}

/// States that the projections take a fork apart.
#[ext(name = ForkLaws, defunc(via = laws))]
pub impl<This, A, C, D> This
where
    This: Fork<A, C, D> + Exl<C, D> + Exr<C, D> + Denote<A, C> + Denote<A, D>,
    This: Compose<A, <This as Cartesian>::Prod<C, D>, C> + Compose<A, <This as Cartesian>::Prod<C, D>, D>,
    <This as Category>::Hom<A, C>: Clone,
    <This as Category>::Hom<A, D>: Clone,
    A: Clone,
    C: PartialEq + Debug,
    D: PartialEq + Debug,
{
    /// Holds that `exl ∘ (f △ g)` is `f` and `exr ∘ (f △ g)` is `g`.
    fn projections_take_a_fork_apart(
        &self,
        input: &(<This as Category>::Hom<A, C>, <This as Category>::Hom<A, D>, A),
    ) -> Result<()> {
        let (f, g, a) = input;
        let left = self.compose(self.exl(), self.fork(f.clone(), g.clone()));
        let right = self.compose(self.exr(), self.fork(f.clone(), g.clone()));
        let (got, want) = (self.denote(&left, a.clone()), self.denote(f, a.clone()));
        ensure!(got == want, "exl ∘ (f △ g) answers {got:?}, f answers {want:?}");
        let (got, want) = (self.denote(&right, a.clone()), self.denote(g, a.clone()));
        ensure!(got == want, "exr ∘ (f △ g) answers {got:?}, g answers {want:?}");
        Ok(())
    }
}

/// States that a product is exactly its projections.
#[ext(name = ProductLaws, defunc(via = laws))]
pub impl<This, A, B, P> This
where
    This: Cartesian<Prod<A, B> = P> + Exl<A, B> + Exr<A, B> + Fork<P, A, B> + Denote<P, P>,
    P: Clone + PartialEq + Debug,
{
    /// Holds that `exl △ exr` is the identity.
    fn a_product_is_its_projections(&self, p: &P) -> Result<()> {
        let fork = self.fork(self.exl(), self.exr());
        let got = self.denote(&fork, p.clone());
        ensure!(got == *p, "exl △ exr answers {got:?} for {p:?}");
        Ok(())
    }
}

/// States that the unit is terminal: every morphism to it is `it`.
#[ext(name = TerminalLaws, defunc(via = laws))]
pub impl<This, A, U> This
where
    This: Terminal<Unit = U> + It<A> + Denote<A, U>,
    A: Clone,
    U: PartialEq + Debug,
{
    /// Holds that any morphism into the unit answers what `it` does.
    fn every_morphism_to_the_unit_is_it(&self, input: &(<This as Category>::Hom<A, U>, A)) -> Result<()> {
        let (f, a) = input;
        let (got, want) = (self.denote(f, a.clone()), self.denote(&self.it(), a.clone()));
        ensure!(got == want, "f answers {got:?}, it answers {want:?}");
        Ok(())
    }
}

/// States that a join is taken apart by the injections.
#[ext(name = JoinLaws, defunc(via = laws))]
pub impl<This, A, B, C> This
where
    This: Join<A, B, C> + Inl<A, B> + Inr<A, B> + Denote<A, C> + Denote<B, C>,
    This: Compose<A, <This as Cocartesian>::Coprod<A, B>, C> + Compose<B, <This as Cocartesian>::Coprod<A, B>, C>,
    <This as Category>::Hom<A, C>: Clone,
    <This as Category>::Hom<B, C>: Clone,
    A: Clone,
    B: Clone,
    C: PartialEq + Debug,
{
    /// Holds that `(f ▽ g) ∘ inl` is `f` and `(f ▽ g) ∘ inr` is `g`.
    fn injections_take_a_join_apart(
        &self,
        input: &(<This as Category>::Hom<A, C>, <This as Category>::Hom<B, C>, A, B),
    ) -> Result<()> {
        let (f, g, a, b) = input;
        let left = self.compose(self.join(f.clone(), g.clone()), self.inl());
        let right = self.compose(self.join(f.clone(), g.clone()), self.inr());
        let (got, want) = (self.denote(&left, a.clone()), self.denote(f, a.clone()));
        ensure!(got == want, "(f ▽ g) ∘ inl answers {got:?}, f answers {want:?}");
        let (got, want) = (self.denote(&right, b.clone()), self.denote(g, b.clone()));
        ensure!(got == want, "(f ▽ g) ∘ inr answers {got:?}, g answers {want:?}");
        Ok(())
    }
}

/// States that a coproduct is exactly its injections.
#[ext(name = CoproductLaws, defunc(via = laws))]
pub impl<This, A, B, S> This
where
    This: Cocartesian<Coprod<A, B> = S> + Inl<A, B> + Inr<A, B> + Join<A, B, S> + Denote<S, S>,
    S: Clone + PartialEq + Debug,
{
    /// Holds that `inl ▽ inr` is the identity.
    fn a_coproduct_is_its_injections(&self, s: &S) -> Result<()> {
        let join = self.join(self.inl(), self.inr());
        let got = self.denote(&join, s.clone());
        ensure!(got == *s, "inl ▽ inr answers {got:?} for {s:?}");
        Ok(())
    }
}

/// States that a constant answers its value whatever it is given.
#[ext(name = ConstantLaws, defunc(via = laws))]
pub impl<This, A, B> This
where
    This: Constant<A, B> + Denote<A, B>,
    A: Clone,
    B: Clone + PartialEq + Debug,
{
    /// Holds that `const b` answers `b`.
    fn a_constant_answers_its_value(&self, input: &(B, A)) -> Result<()> {
        let (b, a) = input;
        let got = self.denote(&self.constant(b.clone()), a.clone());
        ensure!(got == *b, "const {b:?} answers {got:?}");
        Ok(())
    }
}

/// States that uncurrying undoes currying.
#[ext(name = ClosedLaws, defunc(via = laws))]
pub impl<This, A, B, C, P> This
where
    This: Closed + Cartesian<Prod<A, B> = P> + Curry<A, B, C> + Apply<B, C> + Exl<A, B> + Exr<A, B> + Denote<P, C>,
    This: Compose<P, A, <This as Closed>::Exp<B, C>> + Fork<P, <This as Closed>::Exp<B, C>, B>,
    This: Compose<P, <This as Cartesian>::Prod<<This as Closed>::Exp<B, C>, B>, C>,
    <This as Category>::Hom<P, C>: Clone,
    P: Clone,
    C: PartialEq + Debug,
{
    /// Holds that `uncurry (curry f)` is `f`.
    fn uncurrying_undoes_currying(&self, input: &(<This as Category>::Hom<P, C>, P)) -> Result<()> {
        let (f, p) = input;
        let round = self.uncurry(self.curry(f.clone()));
        let (got, want) = (self.denote(&round, p.clone()), self.denote(f, p.clone()));
        ensure!(got == want, "uncurry (curry f) answers {got:?}, f answers {want:?}");
        Ok(())
    }
}

/// States that distributing an injected component injects the pair.
#[ext(name = DistributiveLaws, defunc(via = laws))]
pub impl<This, A, U, V, AU, AV, S> This
where
    This: Distl<A, U, V> + Cartesian<Prod<A, U> = AU> + Cartesian<Prod<A, V> = AV> + Cocartesian<Coprod<AU, AV> = S>,
    This: Inl<U, V> + Inr<U, V> + Inl<AU, AV> + Inr<AU, AV> + Exl<A, U> + Exr<A, U> + Exl<A, V> + Exr<A, V>,
    This: Compose<AU, U, <This as Cocartesian>::Coprod<U, V>> + Compose<AV, V, <This as Cocartesian>::Coprod<U, V>>,
    This: Fork<AU, A, <This as Cocartesian>::Coprod<U, V>> + Fork<AV, A, <This as Cocartesian>::Coprod<U, V>>,
    This: Compose<AU, <This as Cartesian>::Prod<A, <This as Cocartesian>::Coprod<U, V>>, S>,
    This: Compose<AV, <This as Cartesian>::Prod<A, <This as Cocartesian>::Coprod<U, V>>, S>,
    This: Denote<AU, S> + Denote<AV, S>,
    AU: Clone,
    AV: Clone,
    S: PartialEq + Debug,
{
    /// Holds that `distl ∘ second inl` is `inl` and `distl ∘ second inr` is `inr`.
    fn distributing_an_injection_injects_the_pair(&self, input: &(AU, AV)) -> Result<()> {
        let (au, av) = input;
        let left = self.compose(self.distl(), self.second::<A, U, _>(self.inl()));
        let right = self.compose(self.distl(), self.second::<A, V, _>(self.inr()));
        let (got, want) = (self.denote(&left, au.clone()), self.denote(&Inl::<AU, AV>::inl(self), au.clone()));
        ensure!(got == want, "distl ∘ second inl answers {got:?}, inl answers {want:?}");
        let (got, want) = (self.denote(&right, av.clone()), self.denote(&Inr::<AU, AV>::inr(self), av.clone()));
        ensure!(got == want, "distl ∘ second inr answers {got:?}, inr answers {want:?}");
        Ok(())
    }
}
