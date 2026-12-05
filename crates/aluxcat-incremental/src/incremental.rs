use crate::Change;
use aluxcat_category::{
    Apply, Cartesian, Category, Closed, Compose, Constant, Curry, Denote, Exl, Exr, Fork, Identity, It, Terminal,
};
use core::any::type_name;
use core::fmt::{self, Debug, Formatter};
use std::rc::Rc;

/// The category of incremental computation: a morphism answers its value at an input and how that
/// value changes for a change of the input. Applying the change it answers to its value gives its
/// value at the changed input, exactly.
#[derive(Clone, Copy, Debug, Default)]
pub struct IncCat;

/// A change of `A`'s value into the change of `B`'s, at one input.
pub type Propagate<A, B> = Rc<dyn Fn(A) -> B>;

/// An incremental function from `A` to `B`: the morphism of [`IncCat`].
pub struct Inc<A, B>(Rc<dyn Fn(A) -> (B, Propagate<A, B>)>);

impl<A, B> Inc<A, B> {
    /// States an incremental function by its value and change propagation at each input.
    pub fn new(f: impl Fn(A) -> (B, Propagate<A, B>) + 'static) -> Self {
        Self(Rc::new(f))
    }

    /// The value at `a`, and how it changes for a change of `a`.
    pub fn at(&self, a: A) -> (B, Propagate<A, B>) {
        (self.0)(a)
    }

    /// The value after changing `a` by `change`, from the value at `a` and the change it makes.
    pub fn update(&self, a: A, change: A) -> B
    where
        B: Change,
    {
        let (b, propagate) = self.at(a);
        b.apply(propagate(change))
    }
}

/// States a primitive by recomputing: the change is between the values before and after.
pub(crate) fn recomputed<A, B>(f: impl Fn(A) -> B + 'static) -> Inc<A, B>
where
    A: Change + 'static,
    B: Change + 'static,
{
    let f = Rc::new(f);
    Inc::new(move |a: A| {
        let old = f(a.clone());
        let (f, before, at) = (f.clone(), old.clone(), a);
        (old, Rc::new(move |da: A| B::between(before.clone(), f(at.clone().apply(da)))))
    })
}

impl<A, B> Clone for Inc<A, B> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<A, B> Debug for Inc<A, B> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "inc({}) -> {}", type_name::<A>(), type_name::<B>())
    }
}

impl Category for IncCat {
    type Hom<A, B> = Inc<A, B>;
}

impl Cartesian for IncCat {
    type Prod<A, B> = (A, B);
}

impl Closed for IncCat {
    type Exp<A, B> = Function<A, B>;
}

impl Terminal for IncCat {
    type Unit = ();
}

impl<A> Identity<A> for IncCat
where
    A: 'static,
{
    fn id(&self) -> Inc<A, A> {
        Inc::new(|a| (a, Rc::new(|da| da)))
    }
}

impl<A, B, C> Compose<A, B, C> for IncCat
where
    A: 'static,
    B: 'static,
    C: 'static,
{
    /// The changes chain: `g`'s propagation at `f`'s value, after `f`'s.
    fn compose(&self, g: Inc<B, C>, f: Inc<A, B>) -> Inc<A, C> {
        Inc::new(move |a| {
            let (b, df) = f.at(a);
            let (c, dg) = g.at(b);
            (c, Rc::new(move |da| dg(df(da))))
        })
    }
}

impl<A, B> Exl<A, B> for IncCat
where
    A: 'static,
    B: 'static,
{
    fn exl(&self) -> Inc<(A, B), A> {
        Inc::new(|(a, _)| (a, Rc::new(|(da, _)| da)))
    }
}

impl<A, B> Exr<A, B> for IncCat
where
    A: 'static,
    B: 'static,
{
    fn exr(&self) -> Inc<(A, B), B> {
        Inc::new(|(_, b)| (b, Rc::new(|(_, db)| db)))
    }
}

impl<A, C, D> Fork<A, C, D> for IncCat
where
    A: Clone + 'static,
    C: 'static,
    D: 'static,
{
    fn fork(&self, f: Inc<A, C>, g: Inc<A, D>) -> Inc<A, (C, D)> {
        Inc::new(move |a: A| {
            let (c, df) = f.at(a.clone());
            let (d, dg) = g.at(a);
            ((c, d), Rc::new(move |da: A| (df(da.clone()), dg(da))))
        })
    }
}

impl<A> It<A> for IncCat
where
    A: 'static,
{
    fn it(&self) -> Inc<A, ()> {
        Inc::new(|_| ((), Rc::new(|_| ())))
    }
}

impl<A, B> Constant<A, B> for IncCat
where
    A: 'static,
    B: Change + 'static,
{
    /// A constant does not change.
    fn constant(&self, b: B) -> Inc<A, B> {
        let kept = B::between(b.clone(), b.clone());
        Inc::new(move |_| {
            (
                b.clone(),
                Rc::new({
                    let kept = kept.clone();
                    move |_| kept.clone()
                }),
            )
        })
    }
}

impl<A, B> Denote<A, B> for IncCat {
    fn denote(&self, f: &Inc<A, B>, a: A) -> B {
        f.at(a).0
    }
}

/// A function value, which is also its own change: a function changes by being replaced.
pub enum Function<A, B> {
    /// The function itself, or the change replacing a function by it.
    Is(Inc<A, B>),
    /// The change that keeps a function as it is.
    Same,
}

impl<A, B> Clone for Function<A, B> {
    fn clone(&self) -> Self {
        match self {
            Function::Is(f) => Function::Is(f.clone()),
            Function::Same => Function::Same,
        }
    }
}

impl<A, B> Debug for Function<A, B> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Function::Is(inc) => inc.fmt(f),
            Function::Same => f.write_str("same"),
        }
    }
}

impl<A, B> Change for Function<A, B> {
    fn apply(self, change: Self) -> Self {
        match change {
            Function::Same => self,
            replaced @ Function::Is(_) => replaced,
        }
    }

    fn between(_: Self, new: Self) -> Self {
        new
    }
}

impl<A, B> Function<A, B> {
    fn inc(&self) -> &Inc<A, B> {
        match self {
            Function::Is(f) => f,
            Function::Same => unreachable!("a function value is a function; `Same` is only a change"),
        }
    }
}

/// Applying a function value: a kept function propagates the argument's change through its own; a
/// replaced one is the change between the old result and the new function's at the changed argument.
impl<A, B> Apply<A, B> for IncCat
where
    A: Change + 'static,
    B: Change + 'static,
{
    fn apply(&self) -> Inc<(Function<A, B>, A), B> {
        Inc::new(|(f, a): (Function<A, B>, A)| {
            let f = f.inc().clone();
            let (b, propagate) = f.at(a.clone());
            let before = b.clone();
            (
                b,
                Rc::new(move |(df, da): (Function<A, B>, A)| match df {
                    Function::Same => propagate(da),
                    Function::Is(g) => B::between(before.clone(), g.at(a.clone().apply(da)).0),
                }),
            )
        })
    }
}

/// Currying: the function value at `a` is `f` beside `a`; a change of `a` replaces it by the one beside
/// the changed `a`.
impl<A, B, C> Curry<A, B, C> for IncCat
where
    A: Change + 'static,
    B: Change + 'static,
    C: 'static,
{
    fn curry(&self, f: Inc<(A, B), C>) -> Inc<A, Function<B, C>> {
        Inc::new(move |a: A| {
            let beside = |f: Inc<(A, B), C>, a: A| {
                Function::Is(Inc::new(move |b: B| {
                    let (c, propagate) = f.at((a.clone(), b));
                    let kept = A::between(a.clone(), a.clone());
                    (c, Rc::new(move |db: B| propagate((kept.clone(), db))) as Propagate<B, C>)
                }))
            };
            let (g, at) = (f.clone(), a.clone());
            (beside(f.clone(), a), Rc::new(move |da: A| beside(g.clone(), at.clone().apply(da))))
        })
    }
}
