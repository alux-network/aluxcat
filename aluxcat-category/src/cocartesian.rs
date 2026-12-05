use crate::{Category, Compose, Identity};
use alux_ext::ext;

/// A category with coproducts: the carrier owns its coproduct object.
pub trait Cocartesian: Category {
    /// The coproduct of `A` and `B`.
    type Coprod<A, B>;
}

/// The left injection into `A + B`.
pub trait Inl<A, B>: Cocartesian {
    /// `inl`: the left alternative.
    fn inl(&self) -> Self::Hom<A, Self::Coprod<A, B>>;
}

/// The right injection into `A + B`.
pub trait Inr<A, B>: Cocartesian {
    /// `inr`: the right alternative.
    fn inr(&self) -> Self::Hom<B, Self::Coprod<A, B>>;
}

/// The case analysis of two morphisms into one target.
pub trait Join<A, B, C>: Cocartesian {
    /// `f ▽ g` (Haskell `|||`): `f` on the left alternative, `g` on the right.
    fn join(&self, f: Self::Hom<A, C>, g: Self::Hom<B, C>) -> Self::Hom<Self::Coprod<A, B>, C>;
}

/// The monoidal and braided structure every cocartesian category derives.
#[ext(name = CocartesianExt)]
pub impl<This> This
where
    This: Cocartesian,
{
    /// `f + g` (Haskell `+++`): each morphism on its own alternative.
    fn plus<A, B, C, D>(
        &self,
        f: This::Hom<A, C>,
        g: This::Hom<B, D>,
    ) -> This::Hom<This::Coprod<A, B>, This::Coprod<C, D>>
    where
        This: Inl<C, D>
            + Inr<C, D>
            + Compose<A, C, <This as Cocartesian>::Coprod<C, D>>
            + Compose<B, D, <This as Cocartesian>::Coprod<C, D>>,
        This: Join<A, B, <This as Cocartesian>::Coprod<C, D>>,
    {
        let left = self.compose(self.inl(), f);
        let right = self.compose(self.inr(), g);
        self.join(left, right)
    }

    /// `jam`: either alternative, as it is.
    fn jam<A>(&self) -> This::Hom<This::Coprod<A, A>, A>
    where
        This: Identity<A> + Join<A, A, A>,
    {
        self.join(self.id(), self.id())
    }

    /// `swap`: the alternatives exchanged.
    fn swap_sum<A, B>(&self) -> This::Hom<This::Coprod<A, B>, This::Coprod<B, A>>
    where
        This: Inl<B, A> + Inr<B, A> + Join<A, B, <This as Cocartesian>::Coprod<B, A>>,
    {
        self.join(self.inr(), self.inl())
    }
}
