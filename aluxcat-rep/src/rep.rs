use aluxcat_category::Category;

/// A value of `A` as the fields `F` it is made of, and back: concat's `RepCat` for a product.
pub trait Fields<A, F>: Category {
    /// `repr`: the value taken apart into its fields.
    fn repr_fields(&self) -> Self::Hom<A, F>;

    /// `abst`: the value made from its fields.
    fn abst_fields(&self) -> Self::Hom<F, A>;
}

/// A value of `A` as the one alternative `S` it carries, and back: concat's `RepCat` for a sum.
pub trait Alternatives<A, S>: Category {
    /// `repr`: the alternative the value carries.
    fn repr_alternative(&self) -> Self::Hom<A, S>;

    /// `abst`: the value made from its alternative.
    fn abst_alternative(&self) -> Self::Hom<S, A>;
}
