use aluxcat_array::{Indexed, Project, Tabulate};
use aluxcat_category::{
    Cartesian, Category, Cocartesian, Compose, Constant, Denote, Distl, Distr, Exl, Exr, Fork, Identity, Inl, Inr, It,
    Join, Terminal,
};
use core::fmt::{self, Debug, Display, Formatter};

/// The category of chains over `K`, concat's `Chain k`: a morphism is the sequence of `K`'s primitives
/// it composes, first applied first, beside the morphism of `K` they compose to. Composition
/// concatenates; a fork is `dup`, then the left side under `first`, then the right under `second`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ChainCat<K>(pub K);

/// A morphism of `K` as the primitives it composes: the morphism of [`ChainCat`].
#[derive(Clone)]
pub struct Chain<H> {
    links: Vec<String>,
    eval: H,
}

impl<H> Chain<H> {
    /// One primitive, `name`, meaning `eval`.
    pub fn pure(name: impl Into<String>, eval: H) -> Self {
        Self { links: vec![name.into()], eval }
    }

    /// `toList`: the primitives, first applied first.
    pub fn links(&self) -> &[String] {
        &self.links
    }

    /// `evalChain`: the morphism of `K` the chain composes to.
    pub fn eval(&self) -> &H {
        &self.eval
    }

    /// The morphism of `K`.
    pub fn into_eval(self) -> H {
        self.eval
    }
}

impl<H> Debug for Chain<H> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Debug::fmt(&self.links, f)
    }
}

impl<H> Display for Chain<H> {
    /// The primitives in order, separated by `;`.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.links.join("; "))
    }
}

/// Each link of `chain`, under `wrapper`.
fn under<H>(wrapper: &str, chain: Chain<H>) -> (Vec<String>, H) {
    (chain.links.into_iter().map(|link| format!("{wrapper} ({link})")).collect(), chain.eval)
}

impl<K> Category for ChainCat<K>
where
    K: Category,
{
    type Hom<A, B> = Chain<K::Hom<A, B>>;
}

impl<K> Cartesian for ChainCat<K>
where
    K: Cartesian,
{
    type Prod<A, B> = K::Prod<A, B>;
}

impl<K> Cocartesian for ChainCat<K>
where
    K: Cocartesian,
{
    type Coprod<A, B> = K::Coprod<A, B>;
}

impl<K> Terminal for ChainCat<K>
where
    K: Terminal,
{
    type Unit = K::Unit;
}

impl<K> Indexed for ChainCat<K>
where
    K: Indexed,
{
    type Arr<A, const N: usize> = K::Arr<A, N>;
}

impl<K, A> Identity<A> for ChainCat<K>
where
    K: Identity<A>,
{
    /// `Nil`: no links.
    fn id(&self) -> Self::Hom<A, A> {
        Chain { links: Vec::new(), eval: self.0.id() }
    }
}

impl<K, A, B, C> Compose<A, B, C> for ChainCat<K>
where
    K: Compose<A, B, C>,
{
    /// `f`'s links, then `g`'s.
    fn compose(&self, g: Self::Hom<B, C>, f: Self::Hom<A, B>) -> Self::Hom<A, C> {
        let mut links = f.links;
        links.extend(g.links);
        Chain { links, eval: self.0.compose(g.eval, f.eval) }
    }
}

impl<K, A, C, D> Fork<A, C, D> for ChainCat<K>
where
    K: Fork<A, C, D>,
{
    /// `dup`, then `f`'s links under `first` and `g`'s under `second`.
    fn fork(&self, f: Self::Hom<A, C>, g: Self::Hom<A, D>) -> Self::Hom<A, K::Prod<C, D>> {
        let (left, f) = under("first", f);
        let (right, g) = under("second", g);
        let links = core::iter::once("dup".to_owned()).chain(left).chain(right).collect();
        Chain { links, eval: self.0.fork(f, g) }
    }
}

impl<K, A, B, C> Join<A, B, C> for ChainCat<K>
where
    K: Join<A, B, C>,
{
    /// `f`'s links under `left` and `g`'s under `right`, then `jam`.
    fn join(&self, f: Self::Hom<A, C>, g: Self::Hom<B, C>) -> Self::Hom<K::Coprod<A, B>, C> {
        let (left, f) = under("left", f);
        let (right, g) = under("right", g);
        let links = left.into_iter().chain(right).chain(core::iter::once("jam".to_owned())).collect();
        Chain { links, eval: self.0.join(f, g) }
    }
}

impl<K, A, B, const N: usize> Tabulate<A, B, N> for ChainCat<K>
where
    K: Tabulate<A, B, N>,
{
    /// `copy N`, then each component's links under its index.
    fn tabulate(&self, fs: [Self::Hom<A, B>; N]) -> Self::Hom<A, K::Arr<B, N>> {
        let mut links = vec![format!("copy {N}")];
        let mut evals = Vec::with_capacity(N);
        for (i, f) in fs.into_iter().enumerate() {
            let (inner, eval) = under(&format!("[{i}]"), f);
            links.extend(inner);
            evals.push(eval);
        }
        let mut evals = evals.into_iter();
        let eval = self.0.tabulate(core::array::from_fn(|_| evals.next().expect("a component")));
        Chain { links, eval }
    }
}

impl<K, A, const N: usize> Project<A, N> for ChainCat<K>
where
    K: Project<A, N>,
{
    fn project(&self, index: usize) -> Self::Hom<K::Arr<A, N>, A> {
        Chain::pure(format!("at {index}"), self.0.project(index))
    }
}

impl<K, A, B> Constant<A, B> for ChainCat<K>
where
    K: Constant<A, B>,
    B: Debug,
{
    fn constant(&self, b: B) -> Self::Hom<A, B> {
        Chain::pure(format!("const {b:?}"), self.0.constant(b))
    }
}

impl<K, A, B> Denote<A, B> for ChainCat<K>
where
    K: Denote<A, B>,
{
    /// What the composed morphism denotes.
    fn denote(&self, f: &Self::Hom<A, B>, a: A) -> B {
        self.0.denote(&f.eval, a)
    }
}

/// States a capability of `ChainCat<K>` whose every operation is one link, from `K`'s.
macro_rules! lift {
    ($trait:ident < $($p:ident),* > { $($op:ident : $from:ty => $to:ty),+ $(,)? }) => {
        impl<K, $($p),*> $trait<$($p),*> for ChainCat<K>
        where
            K: $trait<$($p),*>,
        {
            $(fn $op(&self) -> Self::Hom<$from, $to> {
                Chain::pure(stringify!($op), self.0.$op())
            })+
        }
    };
}

lift!(Exl<A, B> { exl: Self::Prod<A, B> => A });
lift!(Exr<A, B> { exr: Self::Prod<A, B> => B });
lift!(It<A> { it: A => Self::Unit });
lift!(Inl<A, B> { inl: A => Self::Coprod<A, B> });
lift!(Inr<A, B> { inr: B => Self::Coprod<A, B> });
lift!(Distl<A, U, V> { distl: Self::Prod<A, Self::Coprod<U, V>> => Self::Coprod<Self::Prod<A, U>, Self::Prod<A, V>> });
lift!(Distr<U, V, B> { distr: Self::Prod<Self::Coprod<U, V>, B> => Self::Coprod<Self::Prod<U, B>, Self::Prod<V, B>> });

pub(crate) use lift;
