use aluxcat_category::Cartesian;

/// A category with an object of truth values: the carrier owns it.
pub trait Boolean: Cartesian {
    /// Truth values, concat's `BoolOf k`.
    type Bool;
}

/// The carrier's truth values as Rust's, for a truth stated as a literal.
pub trait Truth: Boolean {
    /// The truth value `value` means.
    fn truth(&self, value: bool) -> Self::Bool;
}

/// The connectives over the carrier's truth values.
pub trait Logic: Boolean {
    /// `not`.
    fn not(&self) -> Self::Hom<Self::Bool, Self::Bool>;

    /// `and`.
    fn and(&self) -> Self::Hom<Self::Prod<Self::Bool, Self::Bool>, Self::Bool>;

    /// `or`.
    fn or(&self) -> Self::Hom<Self::Prod<Self::Bool, Self::Bool>, Self::Bool>;

    /// `xor`.
    fn xor(&self) -> Self::Hom<Self::Prod<Self::Bool, Self::Bool>, Self::Bool>;
}

/// Choice between two values of `A` by a truth value.
pub trait Conditional<A>: Boolean {
    /// `if c then a else b`, of `(c, (a, b))`.
    fn if_then_else(&self) -> Self::Hom<Self::Prod<Self::Bool, Self::Prod<A, A>>, A>;
}
