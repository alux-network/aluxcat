use aluxcat_category::{Cartesian, Category, Compose, Constant, Denote, Exl, Exr, Fork, Identity, It, Terminal};
use aluxcat_linear::{Jam, Scale, Zero};

/// Two interpretations of each morphism at once: the product category of `K` and `L`. Every
/// operation is both's. With `aluxcat-matrix` and `aluxcat-circuit` it is concat's
/// `LC`: a linear map as its matrix and as its circuit.
#[derive(Clone, Copy, Debug, Default)]
pub struct BothCat<K, L>(pub K, pub L);

/// A morphism in both: the morphism of [`BothCat`].
#[derive(Clone, Debug)]
pub struct Both<F, G>(pub F, pub G);

impl<K, L> Category for BothCat<K, L>
where
    K: Category,
    L: Category,
{
    type Hom<A, B> = Both<K::Hom<A, B>, L::Hom<A, B>>;
}

impl<K, L> Cartesian for BothCat<K, L>
where
    K: Cartesian,
    L: Cartesian,
{
    type Prod<A, B> = (A, B);
}

impl<K, L> Terminal for BothCat<K, L>
where
    K: Terminal,
    L: Terminal,
{
    type Unit = ();
}

impl<K, L, A> Identity<A> for BothCat<K, L>
where
    K: Identity<A>,
    L: Identity<A>,
{
    fn id(&self) -> Self::Hom<A, A> {
        Both(self.0.id(), self.1.id())
    }
}

impl<K, L, A, B, C> Compose<A, B, C> for BothCat<K, L>
where
    K: Compose<A, B, C>,
    L: Compose<A, B, C>,
{
    fn compose(&self, g: Self::Hom<B, C>, f: Self::Hom<A, B>) -> Self::Hom<A, C> {
        Both(self.0.compose(g.0, f.0), self.1.compose(g.1, f.1))
    }
}

impl<K, L, A, C, D> Fork<A, C, D> for BothCat<K, L>
where
    K: Fork<A, C, D> + Cartesian<Prod<C, D> = (C, D)>,
    L: Fork<A, C, D> + Cartesian<Prod<C, D> = (C, D)>,
{
    fn fork(&self, f: Self::Hom<A, C>, g: Self::Hom<A, D>) -> Self::Hom<A, (C, D)> {
        Both(self.0.fork(f.0, g.0), self.1.fork(f.1, g.1))
    }
}

impl<K, L, A, B> Constant<A, B> for BothCat<K, L>
where
    K: Constant<A, B>,
    L: Constant<A, B>,
    B: Clone,
{
    fn constant(&self, b: B) -> Self::Hom<A, B> {
        Both(self.0.constant(b.clone()), self.1.constant(b))
    }
}

impl<K, L> Scale<f64> for BothCat<K, L>
where
    K: Scale<f64>,
    L: Scale<f64>,
{
    fn scale(&self, s: f64) -> Self::Hom<f64, f64> {
        Both(self.0.scale(s), self.1.scale(s))
    }
}

impl<K, L, A, B> Denote<A, B> for BothCat<K, L>
where
    K: Denote<A, B>,
    L: Category,
{
    /// What the first interpretation denotes.
    fn denote(&self, f: &Self::Hom<A, B>, a: A) -> B {
        self.0.denote(&f.0, a)
    }
}

/// States a capability of `BothCat<K, L>` from both's, at objects both build as tuples.
macro_rules! lift {
    ($trait:ident < $($p:ident),* > [$($same:tt)*] { $($op:ident : $from:ty => $to:ty),+ $(,)? }) => {
        impl<K, L, $($p),*> $trait<$($p),*> for BothCat<K, L>
        where
            K: $trait<$($p),*> $($same)*,
            L: $trait<$($p),*> $($same)*,
        {
            $(fn $op(&self) -> Self::Hom<$from, $to> {
                Both(self.0.$op(), self.1.$op())
            })+
        }
    };
}

lift!(Exl<A, B> [+ Cartesian<Prod<A, B> = (A, B)>] { exl: (A, B) => A });
lift!(Exr<A, B> [+ Cartesian<Prod<A, B> = (A, B)>] { exr: (A, B) => B });
lift!(It<A> [+ Terminal<Unit = ()>] { it: A => () });
lift!(Zero<A, B> [] { zero: A => B });
lift!(Jam<A> [+ Cartesian<Prod<A, A> = (A, A)>] { jam: (A, A) => A });
