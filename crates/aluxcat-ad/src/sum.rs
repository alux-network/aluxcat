use crate::{Ad, Diff, Dual};
use alux_shape::{Sum, Sum2};
use aluxcat_category::{Cartesian, Category, Cocartesian, Compose, Distl, Exl, Exr, Fork, Inl, Inr, Join};
use aluxcat_fn::NestSum;
use aluxcat_linear::{Unl, Unr};
use aluxcat_rep::Alternatives;

/// A coproduct is differentiated on the alternative it holds: a change to a value on the left is a
/// change on the left, so `join`'s derivative is the derivative of the branch taken after `unl` or
/// `unr`, as `if`'s is the derivative of the alternative chosen.
impl<K> Cocartesian for Ad<K>
where
    K: Category,
{
    type Coprod<A, B> = Sum2<A, B>;
}

impl<K, A, B> Inl<A, B> for Ad<K>
where
    K: Inl<A, B> + Cocartesian<Coprod<A, B> = Sum2<A, B>> + Clone + 'static,
    A: 'static,
    B: 'static,
{
    fn inl(&self) -> Diff<A, Sum2<A, B>, K::Hom<A, Sum2<A, B>>> {
        let k = self.0.clone();
        Diff::new(move |a| (Sum2::A(a), k.inl()))
    }
}

impl<K, A, B> Inr<A, B> for Ad<K>
where
    K: Inr<A, B> + Cocartesian<Coprod<A, B> = Sum2<A, B>> + Clone + 'static,
    A: 'static,
    B: 'static,
{
    fn inr(&self) -> Diff<B, Sum2<A, B>, K::Hom<B, Sum2<A, B>>> {
        let k = self.0.clone();
        Diff::new(move |b| (Sum2::B(b), k.inr()))
    }
}

impl<K, A, B, C> Join<A, B, C> for Ad<K>
where
    K: Unl<A, B> + Unr<A, B> + Cocartesian<Coprod<A, B> = Sum2<A, B>> + Clone + 'static,
    K: Compose<Sum2<A, B>, A, C> + Compose<Sum2<A, B>, B, C>,
    A: 'static,
    B: 'static,
    C: 'static,
{
    /// The branch taken, after projecting the change onto its alternative.
    fn join(
        &self,
        f: Diff<A, C, K::Hom<A, C>>,
        g: Diff<B, C, K::Hom<B, C>>,
    ) -> Diff<Sum2<A, B>, C, K::Hom<Sum2<A, B>, C>> {
        let k = self.0.clone();
        Diff::new(move |s| match s {
            Sum2::A(a) => {
                let (c, df) = f.at(a);
                (c, k.compose(df, k.unl()))
            }
            Sum2::B(b) => {
                let (c, dg) = g.at(b);
                (c, k.compose(dg, k.unr()))
            }
        })
    }
}

impl<K, A, U, V> Distl<A, U, V> for Ad<K>
where
    K: Exl<A, Sum2<U, V>> + Exr<A, Sum2<U, V>> + Unl<U, V> + Unr<U, V> + Inl<(A, U), (A, V)> + Inr<(A, U), (A, V)>,
    K: Cartesian<Prod<A, Sum2<U, V>> = (A, Sum2<U, V>)>
        + Cartesian<Prod<A, U> = (A, U)>
        + Cartesian<Prod<A, V> = (A, V)>,
    K: Cocartesian<Coprod<U, V> = Sum2<U, V>> + Cocartesian<Coprod<(A, U), (A, V)> = Sum2<(A, U), (A, V)>>,
    K: Compose<(A, Sum2<U, V>), Sum2<U, V>, U> + Compose<(A, Sum2<U, V>), Sum2<U, V>, V>,
    K: Fork<(A, Sum2<U, V>), A, U> + Fork<(A, Sum2<U, V>), A, V>,
    K: Compose<(A, Sum2<U, V>), (A, U), Sum2<(A, U), (A, V)>> + Compose<(A, Sum2<U, V>), (A, V), Sum2<(A, U), (A, V)>>,
    K: Clone + 'static,
    A: 'static,
    U: 'static,
    V: 'static,
{
    /// The pair, on the alternative the sum holds: `inl ∘ (exl △ unl ∘ exr)` on the left.
    fn distl(&self) -> Diff<(A, Sum2<U, V>), Sum2<(A, U), (A, V)>, K::Hom<(A, Sum2<U, V>), Sum2<(A, U), (A, V)>>> {
        let k = self.0.clone();
        Diff::new(move |(a, s): (A, Sum2<U, V>)| match s {
            Sum2::A(u) => {
                let pair = k.fork(k.exl(), k.compose(Unl::<U, V>::unl(&k), k.exr()));
                (Sum2::A((a, u)), k.compose(Inl::<(A, U), (A, V)>::inl(&k), pair))
            }
            Sum2::B(v) => {
                let pair = k.fork(k.exl(), k.compose(Unr::<U, V>::unr(&k), k.exr()));
                (Sum2::B((a, v)), k.compose(Inr::<(A, U), (A, V)>::inr(&k), pair))
            }
        })
    }
}

impl<K, A, S> Alternatives<A, S> for Ad<K>
where
    K: Alternatives<A, S> + Clone + 'static,
    A: Sum + 'static,
    A::Alternatives: NestSum<Nested = S>,
    S: 'static,
{
    /// Taking an enum apart is linear: its derivative is taking the change apart.
    fn repr_alternative(&self) -> Diff<A, S, K::Hom<A, S>> {
        let k = self.0.clone();
        Diff::new(move |a: A| (a.into_alternative().nest(), k.repr_alternative()))
    }

    /// Making an enum is linear: its derivative is making the change.
    fn abst_alternative(&self) -> Diff<S, A, K::Hom<S, A>> {
        let k = self.0.clone();
        Diff::new(move |s: S| (A::from_alternative(A::Alternatives::unnest(s)), k.abst_alternative()))
    }
}

impl<K> Cocartesian for Dual<K>
where
    K: Cocartesian,
{
    type Coprod<A, B> = K::Coprod<A, B>;
}

impl<K, A, B> Inl<A, B> for Dual<K>
where
    K: Unl<A, B>,
{
    /// The transpose of `inl` is `unl`.
    fn inl(&self) -> K::Hom<K::Coprod<A, B>, A> {
        self.0.unl()
    }
}

impl<K, A, B> Inr<A, B> for Dual<K>
where
    K: Unr<A, B>,
{
    /// The transpose of `inr` is `unr`.
    fn inr(&self) -> K::Hom<K::Coprod<A, B>, B> {
        self.0.unr()
    }
}

impl<K, A, B> Unl<A, B> for Dual<K>
where
    K: Inl<A, B>,
{
    /// The transpose of `unl` is `inl`.
    fn unl(&self) -> K::Hom<A, K::Coprod<A, B>> {
        self.0.inl()
    }
}

impl<K, A, B> Unr<A, B> for Dual<K>
where
    K: Inr<A, B>,
{
    /// The transpose of `unr` is `inr`.
    fn unr(&self) -> K::Hom<B, K::Coprod<A, B>> {
        self.0.inr()
    }
}

impl<K, A, S> Alternatives<A, S> for Dual<K>
where
    K: Alternatives<A, S>,
{
    /// The transpose of taking an enum apart is making it.
    fn repr_alternative(&self) -> K::Hom<S, A> {
        self.0.abst_alternative()
    }

    /// The transpose of making an enum is taking it apart.
    fn abst_alternative(&self) -> K::Hom<A, S> {
        self.0.repr_alternative()
    }
}
