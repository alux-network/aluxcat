use crate::{Ad, Diff, Dual};
use alux_shape::Product;
use aluxcat_fn::Nest;
use aluxcat_rep::Fields;

impl<K, A, F> Fields<A, F> for Ad<K>
where
    K: Fields<A, F> + Clone + 'static,
    A: Product + 'static,
    A::Fields: Nest<Nested = F>,
    F: 'static,
{
    /// Taking a struct apart is linear: its derivative is taking the change apart.
    fn repr_fields(&self) -> Diff<A, F, K::Hom<A, F>> {
        let k = self.0.clone();
        Diff::new(move |a: A| (a.into_fields().nest(), k.repr_fields()))
    }

    /// Making a struct is linear: its derivative is making the change.
    fn abst_fields(&self) -> Diff<F, A, K::Hom<F, A>> {
        let k = self.0.clone();
        Diff::new(move |f: F| (A::from_fields(A::Fields::unnest(f)), k.abst_fields()))
    }
}

impl<K, A, F> Fields<A, F> for Dual<K>
where
    K: Fields<A, F>,
{
    /// The transpose of taking a struct apart is making it.
    fn repr_fields(&self) -> K::Hom<F, A> {
        self.0.abst_fields()
    }

    /// The transpose of making a struct is taking it apart.
    fn abst_fields(&self) -> K::Hom<A, F> {
        self.0.repr_fields()
    }
}
