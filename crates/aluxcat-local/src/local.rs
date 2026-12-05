use alux_shape::Sum2;
use aluxcat_category::{Cartesian, Category, Cocartesian, Compose, Denote, Fork, Join, Terminal};
use aluxcat_fn::Function;
use core::fmt::{self, Debug, Formatter};
use std::rc::Rc;

/// The category of local functions, concat's `Local (->)`: a morphism chooses, at each point, the
/// function to apply near it. Composition applies `f`'s choice at `a`, and `g`'s choice where that
/// lands.
#[derive(Clone, Copy, Debug, Default)]
pub struct LocalCat;

/// A function from `A` to `B` chosen at each point: the morphism of [`LocalCat`].
pub struct Local<A, B>(Rc<dyn Fn(&A) -> Function<A, B>>);

impl<A, B> Local<A, B> {
    /// States a morphism by the function it chooses at each point.
    pub fn new(at: impl Fn(&A) -> Function<A, B> + 'static) -> Self {
        Self(Rc::new(at))
    }

    /// `simpleL f`: `f` at every point.
    pub fn simple(f: Function<A, B>) -> Self
    where
        A: 'static,
        B: 'static,
    {
        Self::new(move |_| f.clone())
    }

    /// The function chosen at `a`.
    pub fn at(&self, a: &A) -> Function<A, B> {
        (self.0)(a)
    }
}

impl<A, B> Clone for Local<A, B> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<A, B> Debug for Local<A, B> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("local")
    }
}

impl Category for LocalCat {
    type Hom<A, B> = Local<A, B>;
}

impl Cartesian for LocalCat {
    type Prod<A, B> = (A, B);
}

impl Cocartesian for LocalCat {
    type Coprod<A, B> = Sum2<A, B>;
}

impl Terminal for LocalCat {
    type Unit = ();
}

impl<A, B, C> Compose<A, B, C> for LocalCat
where
    A: Clone + 'static,
    B: 'static,
    C: 'static,
{
    /// At `a`: `f`'s choice there, then `g`'s choice where it lands, `f a a`.
    fn compose(&self, g: Local<B, C>, f: Local<A, B>) -> Local<A, C> {
        Local::new(move |a: &A| {
            let near = f.at(a);
            let after = g.at(&near.call(a.clone()));
            Function::new(move |x| after.call(near.call(x)))
        })
    }
}

impl<A, C, D> Fork<A, C, D> for LocalCat
where
    A: Clone + 'static,
    C: 'static,
    D: 'static,
{
    fn fork(&self, f: Local<A, C>, g: Local<A, D>) -> Local<A, (C, D)> {
        Local::new(move |a: &A| {
            let (f, g) = (f.at(a), g.at(a));
            Function::new(move |x: A| (f.call(x.clone()), g.call(x)))
        })
    }
}

impl<A, B, C> Join<A, B, C> for LocalCat
where
    A: Clone + 'static,
    B: Clone + 'static,
    C: 'static,
{
    /// The branch the point takes, chosen there; a point near it in the other alternative takes the
    /// other branch, chosen at that point.
    fn join(&self, f: Local<A, C>, g: Local<B, C>) -> Local<Sum2<A, B>, C> {
        Local::new(move |_: &Sum2<A, B>| {
            let (f, g) = (f.clone(), g.clone());
            Function::new(move |x| match x {
                Sum2::A(a) => f.at(&a).call(a),
                Sum2::B(b) => g.at(&b).call(b),
            })
        })
    }
}

impl<A, B> Denote<A, B> for LocalCat
where
    A: Clone,
{
    /// The function chosen at `a`, at `a`.
    fn denote(&self, f: &Local<A, B>, a: A) -> B {
        f.at(&a).call(a)
    }
}
