use crate::Category;

/// A category with a terminal object: the carrier owns its unit.
pub trait Terminal: Category {
    /// The terminal object, which every object has exactly one morphism to.
    type Unit;
}

/// The unique morphism from `A` to the unit.
pub trait It<A>: Terminal {
    /// `it`: forgets the input.
    fn it(&self) -> Self::Hom<A, Self::Unit>;
}
