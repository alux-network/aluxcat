/// A category: the carrier owns its morphisms.
///
/// Which objects a carrier admits is stated by its impls of the operations below, never here: an
/// operation takes the objects it relates as trait parameters, so an interpreter bounds them where
/// it implements one.
pub trait Category {
    /// A morphism from `A` to `B`.
    type Hom<A, B>;
}

/// The identity morphism on `A`.
pub trait Identity<A>: Category {
    /// `id`: changes nothing.
    fn id(&self) -> Self::Hom<A, A>;
}

/// Sequential composition through `B`.
pub trait Compose<A, B, C>: Category {
    /// `g ∘ f`: `f` first, then `g`.
    fn compose(&self, g: Self::Hom<B, C>, f: Self::Hom<A, B>) -> Self::Hom<A, C>;
}

/// Composition in diagrammatic order.
#[alux_ext::ext(name = CategoryExt)]
pub impl<This> This
where
    This: Category,
{
    /// `f` then `g`, which is `g ∘ f` read left to right.
    fn then<A, B, C>(&self, f: This::Hom<A, B>, g: This::Hom<B, C>) -> This::Hom<A, C>
    where
        This: Compose<A, B, C>,
    {
        self.compose(g, f)
    }
}
