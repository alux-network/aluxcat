use alux_shape::Sum2;
use aluxcat_category::{
    Apply, Cartesian, Category, Closed, Cocartesian, Compose, Constant, Curry, Denote, Distl, Distr, Exl, Exr, Fork,
    Identity, Inl, Inr, It, Join, Terminal,
};
use core::any::type_name;
use core::fmt::{self, Debug, Formatter};
use std::rc::Rc;

/// The category of Rust functions: a morphism is a [`Function`], a product is a pair, a coproduct
/// is `Sum2`, the unit is `()`, and an exponential is a [`Function`] as a value.
#[derive(Clone, Copy, Debug, Default)]
pub struct FnCat;

/// A shared Rust function from `A` to `B`: the morphism and the exponential of [`FnCat`].
pub struct Function<A, B>(Rc<dyn Fn(A) -> B>);

impl<A, B> Function<A, B> {
    /// Shares `f` as a morphism.
    pub fn new(f: impl Fn(A) -> B + 'static) -> Self {
        Self(Rc::new(f))
    }

    /// Applies the function to `a`.
    pub fn call(&self, a: A) -> B {
        (self.0)(a)
    }
}

impl<A, B> Clone for Function<A, B> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<A, B> Debug for Function<A, B> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "fn({}) -> {}", type_name::<A>(), type_name::<B>())
    }
}

impl Category for FnCat {
    type Hom<A, B> = Function<A, B>;
}

impl Cartesian for FnCat {
    type Prod<A, B> = (A, B);
}

impl Cocartesian for FnCat {
    type Coprod<A, B> = Sum2<A, B>;
}

impl Terminal for FnCat {
    type Unit = ();
}

impl Closed for FnCat {
    type Exp<A, B> = Function<A, B>;
}

impl<A> Identity<A> for FnCat
where
    A: 'static,
{
    fn id(&self) -> Function<A, A> {
        Function::new(|a| a)
    }
}

impl<A, B, C> Compose<A, B, C> for FnCat
where
    A: 'static,
    B: 'static,
    C: 'static,
{
    fn compose(&self, g: Function<B, C>, f: Function<A, B>) -> Function<A, C> {
        Function::new(move |a| g.call(f.call(a)))
    }
}

impl<A, B> Exl<A, B> for FnCat
where
    A: 'static,
    B: 'static,
{
    fn exl(&self) -> Function<(A, B), A> {
        Function::new(|(a, _)| a)
    }
}

impl<A, B> Exr<A, B> for FnCat
where
    A: 'static,
    B: 'static,
{
    fn exr(&self) -> Function<(A, B), B> {
        Function::new(|(_, b)| b)
    }
}

impl<A, C, D> Fork<A, C, D> for FnCat
where
    A: Clone + 'static,
    C: 'static,
    D: 'static,
{
    fn fork(&self, f: Function<A, C>, g: Function<A, D>) -> Function<A, (C, D)> {
        Function::new(move |a: A| (f.call(a.clone()), g.call(a)))
    }
}

impl<A> It<A> for FnCat
where
    A: 'static,
{
    fn it(&self) -> Function<A, ()> {
        Function::new(|_| ())
    }
}

impl<A, B> Inl<A, B> for FnCat
where
    A: 'static,
    B: 'static,
{
    fn inl(&self) -> Function<A, Sum2<A, B>> {
        Function::new(Sum2::A)
    }
}

impl<A, B> Inr<A, B> for FnCat
where
    A: 'static,
    B: 'static,
{
    fn inr(&self) -> Function<B, Sum2<A, B>> {
        Function::new(Sum2::B)
    }
}

impl<A, B, C> Join<A, B, C> for FnCat
where
    A: 'static,
    B: 'static,
    C: 'static,
{
    fn join(&self, f: Function<A, C>, g: Function<B, C>) -> Function<Sum2<A, B>, C> {
        Function::new(move |s| match s {
            Sum2::A(a) => f.call(a),
            Sum2::B(b) => g.call(b),
        })
    }
}

impl<A, U, V> Distl<A, U, V> for FnCat
where
    A: 'static,
    U: 'static,
    V: 'static,
{
    fn distl(&self) -> Function<(A, Sum2<U, V>), Sum2<(A, U), (A, V)>> {
        Function::new(|(a, s)| match s {
            Sum2::A(u) => Sum2::A((a, u)),
            Sum2::B(v) => Sum2::B((a, v)),
        })
    }
}

impl<U, V, B> Distr<U, V, B> for FnCat
where
    U: 'static,
    V: 'static,
    B: 'static,
{
    fn distr(&self) -> Function<(Sum2<U, V>, B), Sum2<(U, B), (V, B)>> {
        Function::new(|(s, b)| match s {
            Sum2::A(u) => Sum2::A((u, b)),
            Sum2::B(v) => Sum2::B((v, b)),
        })
    }
}

impl<A, B> Apply<A, B> for FnCat
where
    A: 'static,
    B: 'static,
{
    fn apply(&self) -> Function<(Function<A, B>, A), B> {
        Function::new(|(f, a): (Function<A, B>, A)| f.call(a))
    }
}

impl<A, B, C> Curry<A, B, C> for FnCat
where
    A: Clone + 'static,
    B: 'static,
    C: 'static,
{
    fn curry(&self, f: Function<(A, B), C>) -> Function<A, Function<B, C>> {
        Function::new(move |a: A| {
            let f = f.clone();
            Function::new(move |b| f.call((a.clone(), b)))
        })
    }
}

impl<A, B> Constant<A, B> for FnCat
where
    A: 'static,
    B: Clone + 'static,
{
    fn constant(&self, b: B) -> Function<A, B> {
        Function::new(move |_| b.clone())
    }
}

impl<A, B> Denote<A, B> for FnCat {
    fn denote(&self, f: &Function<A, B>, a: A) -> B {
        f.call(a)
    }
}
