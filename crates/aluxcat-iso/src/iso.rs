use aluxcat_category::{Cartesian, CartesianExt as _, Category, Compose, Denote, Exl, Exr, Fork, Identity};
use aluxcat_num::Num;
use aluxcat_rep::Fields;

/// The category of isomorphisms over `K`, concat's `Iso k`: a morphism is a morphism of `K` with its
/// inverse. Composition composes both ways, the inverse in the opposite order.
#[derive(Clone, Copy, Debug, Default)]
pub struct IsoCat<K>(pub K);

/// An isomorphism: `fwd`, and `rev` undoing it. The morphism of [`IsoCat`].
#[derive(Clone, Debug)]
pub struct Iso<F, R> {
    /// `isoFwd`.
    pub fwd: F,
    /// `isoRev`.
    pub rev: R,
}

impl<K> Category for IsoCat<K>
where
    K: Category,
{
    type Hom<A, B> = Iso<K::Hom<A, B>, K::Hom<B, A>>;
}

impl<K> Cartesian for IsoCat<K>
where
    K: Cartesian,
{
    type Prod<A, B> = K::Prod<A, B>;
}

impl<K, A> Identity<A> for IsoCat<K>
where
    K: Identity<A>,
{
    fn id(&self) -> Iso<K::Hom<A, A>, K::Hom<A, A>> {
        Iso { fwd: self.0.id(), rev: self.0.id() }
    }
}

impl<K, A, B, C> Compose<A, B, C> for IsoCat<K>
where
    K: Compose<A, B, C> + Compose<C, B, A>,
{
    /// `g ∘ f`, undone by `f⁻¹ ∘ g⁻¹`.
    fn compose(&self, g: Self::Hom<B, C>, f: Self::Hom<A, B>) -> Self::Hom<A, C> {
        Iso {
            fwd: Compose::<A, B, C>::compose(&self.0, g.fwd, f.fwd),
            rev: Compose::<C, B, A>::compose(&self.0, f.rev, g.rev),
        }
    }
}

impl<K, A, B> Denote<A, B> for IsoCat<K>
where
    K: Denote<A, B>,
{
    /// The forward direction.
    fn denote(&self, f: &Self::Hom<A, B>, a: A) -> B {
        self.0.denote(&f.fwd, a)
    }
}

impl<K> IsoCat<K>
where
    K: Category,
{
    /// `inv`: the isomorphism the other way.
    pub fn inv<A, B>(&self, f: Iso<K::Hom<A, B>, K::Hom<B, A>>) -> Iso<K::Hom<B, A>, K::Hom<A, B>> {
        Iso { fwd: f.rev, rev: f.fwd }
    }

    /// `involution`: a morphism that is its own inverse.
    pub fn involution<A>(&self, f: K::Hom<A, A>) -> Iso<K::Hom<A, A>, K::Hom<A, A>>
    where
        K::Hom<A, A>: Clone,
    {
        Iso { fwd: f.clone(), rev: f }
    }

    /// `swapP`: the components exchanged, its own inverse.
    pub fn swap<A, B>(&self) -> Iso<K::Hom<(A, B), (B, A)>, K::Hom<(B, A), (A, B)>>
    where
        K: Cartesian<Prod<A, B> = (A, B)> + Cartesian<Prod<B, A> = (B, A)>,
        K: Exl<A, B> + Exr<A, B> + Fork<(A, B), B, A> + Exl<B, A> + Exr<B, A> + Fork<(B, A), A, B>,
    {
        Iso { fwd: self.0.swap::<A, B>(), rev: self.0.swap::<B, A>() }
    }

    /// `f *** g`: both isomorphisms, side by side.
    pub fn cross<A, B, C, D>(
        &self,
        f: Iso<K::Hom<A, C>, K::Hom<C, A>>,
        g: Iso<K::Hom<B, D>, K::Hom<D, B>>,
    ) -> Iso<K::Hom<(A, B), (C, D)>, K::Hom<(C, D), (A, B)>>
    where
        K: Cartesian<Prod<A, B> = (A, B)> + Cartesian<Prod<C, D> = (C, D)>,
        K: Exl<A, B> + Exr<A, B> + Compose<(A, B), A, C> + Compose<(A, B), B, D> + Fork<(A, B), C, D>,
        K: Exl<C, D> + Exr<C, D> + Compose<(C, D), C, A> + Compose<(C, D), D, B> + Fork<(C, D), A, B>,
    {
        Iso { fwd: self.0.cross(f.fwd, g.fwd), rev: self.0.cross(f.rev, g.rev) }
    }

    /// `via f g`: `f` carried along `g`, `g⁻¹ ∘ f ∘ g`, so a change in `B` made in `A`.
    pub fn via<A, B>(
        &self,
        f: Iso<K::Hom<B, B>, K::Hom<B, B>>,
        g: Iso<K::Hom<A, B>, K::Hom<B, A>>,
    ) -> Iso<K::Hom<A, A>, K::Hom<A, A>>
    where
        K: Compose<A, B, B> + Compose<B, B, A> + Compose<A, B, A> + Compose<B, B, B>,
        K::Hom<B, A>: Clone,
        K::Hom<A, B>: Clone,
    {
        let undo = self.inv(g.clone());
        self.compose(undo, self.compose(f, g))
    }

    /// `negate`, its own inverse.
    pub fn negate<A>(&self) -> Iso<K::Hom<A, A>, K::Hom<A, A>>
    where
        K: Num<A>,
        K::Hom<A, A>: Clone,
    {
        self.involution(self.0.negate())
    }

    /// `hasrepIso`: a struct and its fields.
    pub fn fields<A, F>(&self) -> Iso<K::Hom<A, F>, K::Hom<F, A>>
    where
        K: Fields<A, F>,
    {
        Iso { fwd: self.0.repr_fields(), rev: self.0.abst_fields() }
    }
}
