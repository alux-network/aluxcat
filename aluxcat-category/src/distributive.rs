use crate::{Cartesian, Cocartesian};

/// Products distribute over coproducts from the left.
pub trait Distl<A, U, V>: Cartesian + Cocartesian {
    /// `distl`: `A × (U + V)` as `(A × U) + (A × V)`.
    fn distl(&self) -> Self::Hom<Self::Prod<A, Self::Coprod<U, V>>, Self::Coprod<Self::Prod<A, U>, Self::Prod<A, V>>>;
}

/// Products distribute over coproducts from the right.
pub trait Distr<U, V, B>: Cartesian + Cocartesian {
    /// `distr`: `(U + V) × B` as `(U × B) + (V × B)`.
    fn distr(&self) -> Self::Hom<Self::Prod<Self::Coprod<U, V>, B>, Self::Coprod<Self::Prod<U, B>, Self::Prod<V, B>>>;
}
