use crate::{Boolean, Equality, Logic};
use alux_ext::ext;
use aluxcat_category::{Cartesian, CartesianExt as _, Category, Compose, Exl, Exr, Fork, Identity};

/// Implication on `Bool`: what `implies` and `guarded` need of a category, as one capability.
pub trait Implication:
    Logic
    + Identity<<Self as Boolean>::Bool>
    + Exl<<Self as Boolean>::Bool, <Self as Boolean>::Bool>
    + Exr<<Self as Boolean>::Bool, <Self as Boolean>::Bool>
    + Fork<
        <Self as Cartesian>::Prod<<Self as Boolean>::Bool, <Self as Boolean>::Bool>,
        <Self as Boolean>::Bool,
        <Self as Boolean>::Bool,
    > + Compose<
        <Self as Cartesian>::Prod<<Self as Boolean>::Bool, <Self as Boolean>::Bool>,
        <Self as Boolean>::Bool,
        <Self as Boolean>::Bool,
    > + Compose<
        <Self as Cartesian>::Prod<<Self as Boolean>::Bool, <Self as Boolean>::Bool>,
        <Self as Cartesian>::Prod<<Self as Boolean>::Bool, <Self as Boolean>::Bool>,
        <Self as Boolean>::Bool,
    >
{
}

impl<This> Implication for This where
    This: Logic
        + Identity<<This as Boolean>::Bool>
        + Exl<<This as Boolean>::Bool, <This as Boolean>::Bool>
        + Exr<<This as Boolean>::Bool, <This as Boolean>::Bool>
        + Fork<
            <This as Cartesian>::Prod<<This as Boolean>::Bool, <This as Boolean>::Bool>,
            <This as Boolean>::Bool,
            <This as Boolean>::Bool,
        > + Compose<
            <This as Cartesian>::Prod<<This as Boolean>::Bool, <This as Boolean>::Bool>,
            <This as Boolean>::Bool,
            <This as Boolean>::Bool,
        > + Compose<
            <This as Cartesian>::Prod<<This as Boolean>::Bool, <This as Boolean>::Bool>,
            <This as Cartesian>::Prod<<This as Boolean>::Bool, <This as Boolean>::Bool>,
            <This as Boolean>::Bool,
        >
{
}

/// Implication, and the terms a law is stated by: an equation as a morphism, and a precondition
/// guarding it.
#[ext(name = ImplicationExt)]
pub impl<This> This
where
    This: Category,
{
    /// `p ⇒ q`: `or ∘ (not × id)`.
    fn implies(&self) -> This::Hom<This::Prod<This::Bool, This::Bool>, This::Bool>
    where
        This: Implication,
    {
        self.compose(self.or(), self.cross(self.not(), self.id()))
    }

    /// `pre ⇒ law`, pointwise: `implies ∘ (pre △ law)`. A law that holds only where `pre` does.
    fn guarded<A>(&self, pre: This::Hom<A, This::Bool>, law: This::Hom<A, This::Bool>) -> This::Hom<A, This::Bool>
    where
        This: Implication + Fork<A, <This as Boolean>::Bool, <This as Boolean>::Bool>,
        This: Compose<
                A,
                <This as Cartesian>::Prod<<This as Boolean>::Bool, <This as Boolean>::Bool>,
                <This as Boolean>::Bool,
            >,
    {
        self.compose(self.implies(), self.fork(pre, law))
    }

    /// An equation `lhs = rhs` as a morphism: `equal ∘ (lhs △ rhs)`.
    fn agree<A, B>(&self, lhs: This::Hom<A, B>, rhs: This::Hom<A, B>) -> This::Hom<A, This::Bool>
    where
        This: Equality<B> + Fork<A, B, B>,
        This: Compose<A, <This as Cartesian>::Prod<B, B>, <This as Boolean>::Bool>,
    {
        self.compose(self.equal(), self.fork(lhs, rhs))
    }
}
