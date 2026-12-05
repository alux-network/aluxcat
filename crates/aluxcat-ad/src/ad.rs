use aluxcat_category::{Cartesian, Category, Compose, Constant, Denote, Exl, Exr, Fork, Identity, It, Terminal};
use aluxcat_linear::Zero;
use core::any::type_name;
use core::fmt::{self, Debug, Formatter};
use std::rc::Rc;

/// Differentiable functions, with derivatives in the category `K`: Conal Elliott's generalized
/// automatic differentiation.
///
/// A morphism maps `a` to `f a` and the derivative of `f` at `a`, a morphism of `K`. Composing
/// two of them composes their derivatives: the chain rule is how this category composes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ad<K>(pub K);

/// A differentiable function from `A` to `B` whose derivative is a `D`: the morphism of [`Ad`].
pub struct Diff<A, B, D>(Rc<dyn Fn(A) -> (B, D)>);

impl<A, B, D> Diff<A, B, D> {
    /// States a differentiable function by its value and derivative at each input.
    pub fn new(f: impl Fn(A) -> (B, D) + 'static) -> Self {
        Self(Rc::new(f))
    }

    /// The value at `a` and the derivative there.
    pub fn at(&self, a: A) -> (B, D) {
        (self.0)(a)
    }

    /// The derivative at `a`.
    pub fn derivative(&self, a: A) -> D {
        self.at(a).1
    }
}

impl<A, B, D> Clone for Diff<A, B, D> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<A, B, D> Debug for Diff<A, B, D> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "diff({}) -> {}", type_name::<A>(), type_name::<B>())
    }
}

impl<K> Category for Ad<K>
where
    K: Category,
{
    type Hom<A, B> = Diff<A, B, K::Hom<A, B>>;
}

impl<K> Cartesian for Ad<K>
where
    K: Category,
{
    type Prod<A, B> = (A, B);
}

impl<K> Terminal for Ad<K>
where
    K: Category,
{
    type Unit = ();
}

impl<K, A> Identity<A> for Ad<K>
where
    K: Identity<A> + Clone + 'static,
    A: 'static,
{
    fn id(&self) -> Diff<A, A, K::Hom<A, A>> {
        let k = self.0.clone();
        Diff::new(move |a| (a, k.id()))
    }
}

impl<K, A, B, C> Compose<A, B, C> for Ad<K>
where
    K: Compose<A, B, C> + Clone + 'static,
    A: 'static,
    B: 'static,
    C: 'static,
{
    fn compose(&self, g: Diff<B, C, K::Hom<B, C>>, f: Diff<A, B, K::Hom<A, B>>) -> Diff<A, C, K::Hom<A, C>> {
        let k = self.0.clone();
        Diff::new(move |a| {
            let (b, df) = f.at(a);
            let (c, dg) = g.at(b);
            (c, k.compose(dg, df))
        })
    }
}

impl<K, A, B> Exl<A, B> for Ad<K>
where
    K: Exl<A, B> + Cartesian<Prod<A, B> = (A, B)> + Clone + 'static,
    A: 'static,
    B: 'static,
{
    fn exl(&self) -> Diff<(A, B), A, K::Hom<(A, B), A>> {
        let k = self.0.clone();
        Diff::new(move |(a, _)| (a, k.exl()))
    }
}

impl<K, A, B> Exr<A, B> for Ad<K>
where
    K: Exr<A, B> + Cartesian<Prod<A, B> = (A, B)> + Clone + 'static,
    A: 'static,
    B: 'static,
{
    fn exr(&self) -> Diff<(A, B), B, K::Hom<(A, B), B>> {
        let k = self.0.clone();
        Diff::new(move |(_, b)| (b, k.exr()))
    }
}

impl<K, A, C, D> Fork<A, C, D> for Ad<K>
where
    K: Fork<A, C, D> + Cartesian<Prod<C, D> = (C, D)> + Clone + 'static,
    A: Clone + 'static,
    C: 'static,
    D: 'static,
{
    fn fork(&self, f: Diff<A, C, K::Hom<A, C>>, g: Diff<A, D, K::Hom<A, D>>) -> Diff<A, (C, D), K::Hom<A, (C, D)>> {
        let k = self.0.clone();
        Diff::new(move |a: A| {
            let (c, df) = f.at(a.clone());
            let (d, dg) = g.at(a);
            ((c, d), k.fork(df, dg))
        })
    }
}

impl<K, A> It<A> for Ad<K>
where
    K: It<A> + Terminal<Unit = ()> + Clone + 'static,
    A: 'static,
{
    fn it(&self) -> Diff<A, (), K::Hom<A, ()>> {
        let k = self.0.clone();
        Diff::new(move |_| ((), k.it()))
    }
}

impl<K, A, B> Constant<A, B> for Ad<K>
where
    K: Zero<A, B> + Clone + 'static,
    A: 'static,
    B: Clone + 'static,
{
    fn constant(&self, b: B) -> Diff<A, B, K::Hom<A, B>> {
        let k = self.0.clone();
        Diff::new(move |_| (b.clone(), k.zero()))
    }
}

impl<K, A, B> Denote<A, B> for Ad<K>
where
    K: Category,
{
    fn denote(&self, f: &Diff<A, B, K::Hom<A, B>>, a: A) -> B {
        f.at(a).0
    }
}
