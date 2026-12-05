use crate::Category;

/// The meaning of a morphism as a function: what laws are stated through.
///
/// An interpretation whose morphisms mean functions is a functor into Rust functions, and every law
/// of this crate is an equation between two morphisms, read as equality of the functions they mean.
pub trait Denote<A, B>: Category {
    /// Applies the function `f` means to `a`.
    fn denote(&self, f: &Self::Hom<A, B>, a: A) -> B;
}
