use crate::{Ad, Diff, Dual};
use aluxcat_array::{Indexed, Project, Tabulate};
use aluxcat_category::{Cartesian, Category, Compose, Fork, Identity};
use aluxcat_linear::{Jam, Zero};

impl<K> Indexed for Ad<K>
where
    K: Category,
{
    type Arr<A, const N: usize> = [A; N];
}

impl<K, A, const N: usize> Project<A, N> for Ad<K>
where
    K: Project<A, N> + Indexed<Arr<A, N> = [A; N]> + Clone + 'static,
    A: 'static,
{
    /// Projecting is linear: its derivative is the projection.
    fn project(&self, index: usize) -> Diff<[A; N], A, K::Hom<[A; N], A>> {
        let k = self.0.clone();
        Diff::new(move |xs: [A; N]| {
            (xs.into_iter().nth(index).expect("an index below the array's length"), k.project(index))
        })
    }
}

impl<K, A, B, const N: usize> Tabulate<A, B, N> for Ad<K>
where
    K: Tabulate<A, B, N> + Indexed<Arr<B, N> = [B; N]> + Clone + 'static,
    A: Clone + 'static,
    B: 'static,
{
    /// The array of the morphisms' derivatives.
    fn tabulate(&self, fs: [Diff<A, B, K::Hom<A, B>>; N]) -> Diff<A, [B; N], K::Hom<A, [B; N]>> {
        let k = self.0.clone();
        Diff::new(move |a: A| {
            let (values, derivatives): (Vec<B>, Vec<K::Hom<A, B>>) = fs.iter().map(|f| f.at(a.clone())).unzip();
            let values: [B; N] = values.try_into().ok().expect("one value per morphism");
            let derivatives: [K::Hom<A, B>; N] = derivatives.try_into().ok().expect("one derivative per morphism");
            (values, k.tabulate(derivatives))
        })
    }
}

impl<K> Indexed for Dual<K>
where
    K: Indexed,
{
    type Arr<A, const N: usize> = K::Arr<A, N>;
}

impl<K, A, const N: usize> Project<A, N> for Dual<K>
where
    K: Tabulate<A, A, N> + Identity<A> + Zero<A, A>,
{
    /// The transpose of `at i` puts a sensitivity at `i` and zero elsewhere.
    fn project(&self, index: usize) -> K::Hom<A, K::Arr<A, N>> {
        self.0.tabulate(core::array::from_fn(|j| if j == index { self.0.id() } else { self.0.zero() }))
    }
}

impl<K, A, B, const N: usize> Tabulate<A, B, N> for Dual<K>
where
    K: Project<B, N> + Zero<K::Arr<B, N>, A> + Jam<A>,
    K: Compose<K::Arr<B, N>, B, A> + Fork<K::Arr<B, N>, A, A> + Compose<K::Arr<B, N>, <K as Cartesian>::Prod<A, A>, A>,
{
    /// The transpose of a tabulation sums what each component's transpose sends back:
    /// `Σᵢ fᵢᵀ ∘ at i`.
    fn tabulate(&self, fs: [K::Hom<B, A>; N]) -> K::Hom<K::Arr<B, N>, A> {
        let k = &self.0;
        fs.into_iter().enumerate().fold(k.zero(), |sum, (index, f)| {
            let component = k.compose(f, k.project(index));
            k.compose(k.jam(), k.fork(sum, component))
        })
    }
}
