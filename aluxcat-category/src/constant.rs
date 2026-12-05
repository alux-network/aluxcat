use crate::Category;

/// A value of `B` as a morphism from any `A`.
pub trait Constant<A, B>: Category {
    /// `const b`: ignores the input and answers `b`.
    fn constant(&self, b: B) -> Self::Hom<A, B>;
}
