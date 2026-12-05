use alux_ext::ext;
use aluxcat_category::{Cartesian, Category, Compose, Exl, Exr, Fork, Identity};

/// A category with arrays of `N` components: concat's indexed products. The carrier owns them.
pub trait Indexed: Category {
    /// `N` components of `A`.
    type Arr<A, const N: usize>;
}

/// The component of an array at an index, a projection.
pub trait Project<A, const N: usize>: Indexed {
    /// `at i`: the component at `index`, which is below `N`.
    fn project(&self, index: usize) -> Self::Hom<Self::Arr<A, N>, A>;
}

/// An array of morphisms from one source: the fork of `N`.
pub trait Tabulate<A, B, const N: usize>: Indexed {
    /// `[f₀, …, fₙ₋₁]`: each morphism on the same input, as the array of their outputs.
    fn tabulate(&self, fs: [Self::Hom<A, B>; N]) -> Self::Hom<A, Self::Arr<B, N>>;
}

/// The functor structure of arrays at a known length, concat's `FunctorCat`, `PointedCat`, and `ZipCat`, each unrolled
/// into projections and a tabulation.
#[ext(name = ArrayExt)]
pub impl<This> This
where
    This: Indexed,
{
    /// `fmap f`: `[f ∘ at 0, …, f ∘ at N-1]`.
    fn fmap<A, B, XA, XB, F, const N: usize>(&self, f: F) -> This::Hom<XA, XB>
    where
        This: Indexed<Arr<A, N> = XA> + Indexed<Arr<B, N> = XB> + Category<Hom<A, B> = F>,
        This: Project<A, N> + Tabulate<XA, B, N> + Compose<XA, A, B>,
        F: Clone,
    {
        self.tabulate(core::array::from_fn(|i| self.compose(f.clone(), self.project(i))))
    }

    /// `point`: `[id, …, id]`, the value in every component.
    fn point<A, const N: usize>(&self) -> This::Hom<A, This::Arr<A, N>>
    where
        This: Identity<A> + Tabulate<A, A, N>,
    {
        self.tabulate(core::array::from_fn(|_| self.id()))
    }

    /// `zipWith f`: `[f ∘ (at 0 × at 0), …]`, `f` on the components at each index.
    fn zip_with<A, B, C, XA, XB, XC, P, Q, F, const N: usize>(&self, f: F) -> This::Hom<Q, XC>
    where
        This: Indexed<Arr<A, N> = XA> + Indexed<Arr<B, N> = XB> + Indexed<Arr<C, N> = XC>,
        This: Cartesian<Prod<A, B> = P> + Cartesian<Prod<XA, XB> = Q> + Category<Hom<P, C> = F>,
        This: Project<A, N> + Project<B, N> + Tabulate<Q, C, N> + Exl<XA, XB> + Exr<XA, XB> + Fork<Q, A, B>,
        This: Compose<Q, XA, A> + Compose<Q, XB, B> + Compose<Q, P, C>,
        F: Clone,
    {
        self.tabulate(core::array::from_fn(|i| {
            let left = Compose::<Q, XA, A>::compose(self, Project::<A, N>::project(self, i), self.exl());
            let right = Compose::<Q, XB, B>::compose(self, Project::<B, N>::project(self, i), self.exr());
            Compose::<Q, P, C>::compose(self, f.clone(), self.fork(left, right))
        }))
    }
}
