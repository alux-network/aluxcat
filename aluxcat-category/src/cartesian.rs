use crate::{Category, Compose, Identity};
use alux_ext::ext;

/// A category with products: the carrier owns its product object.
pub trait Cartesian: Category {
    /// The product of `A` and `B`.
    type Prod<A, B>;
}

/// The left projection out of `A × B`.
pub trait Exl<A, B>: Cartesian {
    /// `exl`: keeps the left component.
    fn exl(&self) -> Self::Hom<Self::Prod<A, B>, A>;
}

/// The right projection out of `A × B`.
pub trait Exr<A, B>: Cartesian {
    /// `exr`: keeps the right component.
    fn exr(&self) -> Self::Hom<Self::Prod<A, B>, B>;
}

/// The pairing of two morphisms out of one source.
pub trait Fork<A, C, D>: Cartesian {
    /// `f △ g` (Haskell `&&&`): both morphisms on the same input.
    fn fork(&self, f: Self::Hom<A, C>, g: Self::Hom<A, D>) -> Self::Hom<A, Self::Prod<C, D>>;
}

/// The monoidal and braided structure every cartesian category derives.
#[ext(name = CartesianExt)]
pub impl<This> This
where
    This: Cartesian,
{
    /// `f × g` (Haskell `***`): each morphism on its own component.
    fn cross<A, B, C, D>(&self, f: This::Hom<A, C>, g: This::Hom<B, D>) -> This::Hom<This::Prod<A, B>, This::Prod<C, D>>
    where
        This: Exl<A, B>
            + Exr<A, B>
            + Compose<<This as Cartesian>::Prod<A, B>, A, C>
            + Compose<<This as Cartesian>::Prod<A, B>, B, D>,
        This: Fork<<This as Cartesian>::Prod<A, B>, C, D>,
    {
        let left = self.compose(f, self.exl());
        let right = self.compose(g, self.exr());
        self.fork(left, right)
    }

    /// `f` on the left component, the right one kept.
    fn first<A, B, C>(&self, f: This::Hom<A, C>) -> This::Hom<This::Prod<A, B>, This::Prod<C, B>>
    where
        This: Exl<A, B>
            + Exr<A, B>
            + Compose<<This as Cartesian>::Prod<A, B>, A, C>
            + Fork<<This as Cartesian>::Prod<A, B>, C, B>,
    {
        let left = self.compose(f, self.exl());
        self.fork(left, self.exr())
    }

    /// `g` on the right component, the left one kept.
    fn second<A, B, D>(&self, g: This::Hom<B, D>) -> This::Hom<This::Prod<A, B>, This::Prod<A, D>>
    where
        This: Exl<A, B>
            + Exr<A, B>
            + Compose<<This as Cartesian>::Prod<A, B>, B, D>
            + Fork<<This as Cartesian>::Prod<A, B>, A, D>,
    {
        let right = self.compose(g, self.exr());
        self.fork(self.exl(), right)
    }

    /// `dup`: the input twice.
    fn dup<A>(&self) -> This::Hom<A, This::Prod<A, A>>
    where
        This: Identity<A> + Fork<A, A, A>,
    {
        self.fork(self.id(), self.id())
    }

    /// `swap`: the components exchanged.
    fn swap<A, B>(&self) -> This::Hom<This::Prod<A, B>, This::Prod<B, A>>
    where
        This: Exl<A, B> + Exr<A, B> + Fork<<This as Cartesian>::Prod<A, B>, B, A>,
    {
        self.fork(self.exr(), self.exl())
    }
}
