use crate::{Cartesian, CartesianExt as _, Compose, Exl, Exr, Fork};
use alux_ext::ext;

/// A cartesian closed category: the carrier owns its exponential object.
pub trait Closed: Cartesian {
    /// The morphisms from `A` to `B`, as an object.
    type Exp<A, B>;
}

/// Application of an exponential to its argument.
pub trait Apply<A, B>: Closed {
    /// `apply`: the exponential applied to the argument beside it.
    fn apply(&self) -> Self::Hom<Self::Prod<Self::Exp<A, B>, A>, B>;
}

/// Currying: a morphism of a pair as a morphism into an exponential.
pub trait Curry<A, B, C>: Closed {
    /// `curry f`: `A` first, then `B`.
    fn curry(&self, f: Self::Hom<Self::Prod<A, B>, C>) -> Self::Hom<A, Self::Exp<B, C>>;
}

/// The inverse of currying every closed category derives.
#[ext(name = ClosedExt)]
pub impl<This> This
where
    This: Closed,
{
    /// `uncurry g`: `apply ∘ first g`.
    fn uncurry<A, B, C>(&self, g: This::Hom<A, This::Exp<B, C>>) -> This::Hom<This::Prod<A, B>, C>
    where
        This: Exl<A, B> + Exr<A, B> + Compose<<This as Cartesian>::Prod<A, B>, A, <This as Closed>::Exp<B, C>>,
        This: Fork<<This as Cartesian>::Prod<A, B>, <This as Closed>::Exp<B, C>, B> + Apply<B, C>,
        This: Compose<<This as Cartesian>::Prod<A, B>, <This as Cartesian>::Prod<<This as Closed>::Exp<B, C>, B>, C>,
    {
        let applied = self.first(g);
        self.compose(self.apply(), applied)
    }
}
