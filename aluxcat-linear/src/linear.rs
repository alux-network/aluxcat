use aluxcat_category::{Cartesian, Category, Cocartesian};

/// The zero linear map from `A` to `B`.
pub trait Zero<A, B>: Category {
    /// `zero`: every input to the zero of `B`.
    fn zero(&self) -> Self::Hom<A, B>;
}

/// Scaling by a scalar of `S`, a linear map on `S`.
pub trait Scale<S>: Category {
    /// `scale s`: multiplies by `s`.
    fn scale(&self, s: S) -> Self::Hom<S, S>;
}

/// The sum of a pair, a linear map: concat's `jamP`.
pub trait Jam<A>: Cartesian {
    /// `jam`: `(a, b)` to `a + b`.
    fn jam(&self) -> Self::Hom<Self::Prod<A, A>, A>;
}

/// The projection of a coproduct onto its left alternative, a linear map: the value on the left, and
/// zero on the right. The transpose of `inl`.
pub trait Unl<A, B>: Cocartesian {
    /// `unl`.
    fn unl(&self) -> Self::Hom<Self::Coprod<A, B>, A>;
}

/// The projection of a coproduct onto its right alternative, a linear map: the value on the right,
/// and zero on the left. The transpose of `inr`.
pub trait Unr<A, B>: Cocartesian {
    /// `unr`.
    fn unr(&self) -> Self::Hom<Self::Coprod<A, B>, B>;
}
