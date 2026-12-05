use aluxcat_category::{Cartesian, CartesianExt as _, Category, Compose, Exl, Exr, Fork, Identity, It, Terminal};
use aluxcat_linear::{Jam, Scale, Zero};

/// The opposite of a category of linear maps: a morphism from `A` to `B` is a morphism of `K` from
/// `B` to `A`, its transpose. As the derivative category of [`Ad`](crate::Ad) it is reverse-mode
/// differentiation: a derivative maps an output's sensitivity back to the input's.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dual<K>(pub K);

impl<K> Category for Dual<K>
where
    K: Category,
{
    type Hom<A, B> = K::Hom<B, A>;
}

impl<K> Cartesian for Dual<K>
where
    K: Cartesian,
{
    type Prod<A, B> = K::Prod<A, B>;
}

impl<K> Terminal for Dual<K>
where
    K: Terminal,
{
    type Unit = K::Unit;
}

impl<K, A> Identity<A> for Dual<K>
where
    K: Identity<A>,
{
    fn id(&self) -> K::Hom<A, A> {
        self.0.id()
    }
}

impl<K, A, B, C> Compose<A, B, C> for Dual<K>
where
    K: Compose<C, B, A>,
{
    /// The transpose of `g ∘ f` is `fᵀ ∘ gᵀ`.
    fn compose(&self, g: K::Hom<C, B>, f: K::Hom<B, A>) -> K::Hom<C, A> {
        self.0.compose(f, g)
    }
}

impl<K, A, B> Exl<A, B> for Dual<K>
where
    K: Identity<A> + Zero<A, B> + Fork<A, A, B>,
{
    /// The transpose of `exl` puts a sensitivity on the left and zero on the right.
    fn exl(&self) -> K::Hom<A, K::Prod<A, B>> {
        self.0.fork(self.0.id(), self.0.zero())
    }
}

impl<K, A, B> Exr<A, B> for Dual<K>
where
    K: Identity<B> + Zero<B, A> + Fork<B, A, B>,
{
    /// The transpose of `exr` puts zero on the left and a sensitivity on the right.
    fn exr(&self) -> K::Hom<B, K::Prod<A, B>> {
        self.0.fork(self.0.zero(), self.0.id())
    }
}

impl<K, A, C, D> Fork<A, C, D> for Dual<K>
where
    K: Jam<A> + Exl<C, D> + Exr<C, D>,
    K: Compose<<K as Cartesian>::Prod<C, D>, C, A> + Compose<<K as Cartesian>::Prod<C, D>, D, A>,
    K: Fork<<K as Cartesian>::Prod<C, D>, A, A>,
    K: Compose<<K as Cartesian>::Prod<C, D>, <K as Cartesian>::Prod<A, A>, A>,
{
    /// The transpose of `f △ g` sums what the two transposes send back: `jam ∘ (fᵀ × gᵀ)`.
    fn fork(&self, f: K::Hom<C, A>, g: K::Hom<D, A>) -> K::Hom<K::Prod<C, D>, A> {
        self.0.compose(self.0.jam(), self.0.cross(f, g))
    }
}

impl<K, A> It<A> for Dual<K>
where
    K: Terminal + Zero<<K as Terminal>::Unit, A>,
{
    fn it(&self) -> K::Hom<K::Unit, A> {
        self.0.zero()
    }
}

impl<K, A, B> Zero<A, B> for Dual<K>
where
    K: Zero<B, A>,
{
    fn zero(&self) -> K::Hom<B, A> {
        self.0.zero()
    }
}

impl<K, S> Scale<S> for Dual<K>
where
    K: Scale<S>,
{
    /// Scaling is its own transpose.
    fn scale(&self, s: S) -> K::Hom<S, S> {
        self.0.scale(s)
    }
}

impl<K, A> Jam<A> for Dual<K>
where
    K: Identity<A> + Fork<A, A, A>,
{
    /// The transpose of summing is copying: `dup`.
    fn jam(&self) -> K::Hom<A, K::Prod<A, A>> {
        self.0.dup()
    }
}
