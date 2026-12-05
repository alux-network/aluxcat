use alux_shape::Sum2;
use aluxcat_array::{Indexed, Project, Tabulate};
use aluxcat_category::{
    Cartesian, Category, Cocartesian, Compose, Constant, Denote, Distl, Distr, Exl, Exr, Fork, Identity, Inl, Inr, It,
    Join, Terminal,
};
use aluxcat_rep::{Alternatives, Fields};
use aluxcat_stack::{Program, Stacked, Value, run};
use core::fmt::{self, Debug, Formatter};
use core::marker::PhantomData;
use std::rc::Rc;

/// The category of functions between standard representations, concat's `StdFun`: a morphism from
/// `A` to `B` maps the standard form of an `A` to that of a `B`. The standard form is a [`Value`]:
/// numbers, truth values, pairs, sums, and arrays, a struct as its fields and an enum as its
/// alternative, so `repr` and `abst` are the identity.
#[derive(Clone, Copy, Debug, Default)]
pub struct StdCat;

/// A function on standard forms, from that of `A` to that of `B`: the morphism of [`StdCat`].
pub struct StdFn<A, B> {
    f: Rc<dyn Fn(Value) -> Value>,
    objects: PhantomData<fn(A) -> B>,
}

impl<A, B> StdFn<A, B> {
    /// States the function on standard forms.
    pub fn new(f: impl Fn(Value) -> Value + 'static) -> Self {
        Self { f: Rc::new(f), objects: PhantomData }
    }

    /// The function a stack program computes, run on its own stack.
    ///
    /// # Panics
    ///
    /// When the program leaves nothing, which a program built through `StackCat` rules out.
    pub fn from_program(program: &Program<A, B>) -> Self {
        let code = program.code().to_vec();
        Self::new(move |value| {
            let mut stack = vec![value];
            run(&code, &mut stack);
            stack.pop().expect("the program's result")
        })
    }

    /// The function on standard forms.
    pub fn call(&self, value: Value) -> Value {
        (self.f)(value)
    }
}

impl<A, B> Clone for StdFn<A, B> {
    fn clone(&self) -> Self {
        Self { f: self.f.clone(), objects: PhantomData }
    }
}

impl<A, B> Debug for StdFn<A, B> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("standard function")
    }
}

fn identity<A, B>() -> StdFn<A, B> {
    StdFn::new(|value| value)
}

impl Category for StdCat {
    type Hom<A, B> = StdFn<A, B>;
}

impl Cartesian for StdCat {
    type Prod<A, B> = (A, B);
}

impl Cocartesian for StdCat {
    type Coprod<A, B> = Sum2<A, B>;
}

impl Terminal for StdCat {
    type Unit = ();
}

impl Indexed for StdCat {
    type Arr<A, const N: usize> = [A; N];
}

impl<A> Identity<A> for StdCat {
    fn id(&self) -> StdFn<A, A> {
        identity()
    }
}

impl<A, B, C> Compose<A, B, C> for StdCat {
    fn compose(&self, g: StdFn<B, C>, f: StdFn<A, B>) -> StdFn<A, C> {
        let (f, g) = (f.f, g.f);
        StdFn::new(move |value| g(f(value)))
    }
}

impl<A, B> Exl<A, B> for StdCat {
    fn exl(&self) -> StdFn<(A, B), A> {
        StdFn::new(|value| match value {
            Value::Pair(a, _) => *a,
            other => unreachable!("a pair, not {other:?}"),
        })
    }
}

impl<A, B> Exr<A, B> for StdCat {
    fn exr(&self) -> StdFn<(A, B), B> {
        StdFn::new(|value| match value {
            Value::Pair(_, b) => *b,
            other => unreachable!("a pair, not {other:?}"),
        })
    }
}

impl<A, C, D> Fork<A, C, D> for StdCat {
    fn fork(&self, f: StdFn<A, C>, g: StdFn<A, D>) -> StdFn<A, (C, D)> {
        let (f, g) = (f.f, g.f);
        StdFn::new(move |value: Value| Value::Pair(Box::new(f(value.clone())), Box::new(g(value))))
    }
}

impl<A> It<A> for StdCat {
    fn it(&self) -> StdFn<A, ()> {
        StdFn::new(|_| Value::Unit)
    }
}

impl<A, B> Constant<A, B> for StdCat
where
    B: Stacked + Clone + 'static,
{
    /// `const (toStd b)`.
    fn constant(&self, b: B) -> StdFn<A, B> {
        let value = b.into_value();
        StdFn::new(move |_| value.clone())
    }
}

impl<A, B> Inl<A, B> for StdCat {
    fn inl(&self) -> StdFn<A, Sum2<A, B>> {
        StdFn::new(|value| Value::Left(Box::new(value)))
    }
}

impl<A, B> Inr<A, B> for StdCat {
    fn inr(&self) -> StdFn<B, Sum2<A, B>> {
        StdFn::new(|value| Value::Right(Box::new(value)))
    }
}

impl<A, B, C> Join<A, B, C> for StdCat {
    fn join(&self, f: StdFn<A, C>, g: StdFn<B, C>) -> StdFn<Sum2<A, B>, C> {
        let (f, g) = (f.f, g.f);
        StdFn::new(move |value| match value {
            Value::Left(a) => f(*a),
            Value::Right(b) => g(*b),
            other => unreachable!("a sum, not {other:?}"),
        })
    }
}

impl<A, U, V> Distl<A, U, V> for StdCat {
    fn distl(&self) -> StdFn<(A, Sum2<U, V>), Sum2<(A, U), (A, V)>> {
        StdFn::new(|value| match value {
            Value::Pair(a, sum) => match *sum {
                Value::Left(u) => Value::Left(Box::new(Value::Pair(a, u))),
                Value::Right(v) => Value::Right(Box::new(Value::Pair(a, v))),
                other => unreachable!("a sum, not {other:?}"),
            },
            other => unreachable!("a pair, not {other:?}"),
        })
    }
}

impl<U, V, B> Distr<U, V, B> for StdCat {
    fn distr(&self) -> StdFn<(Sum2<U, V>, B), Sum2<(U, B), (V, B)>> {
        StdFn::new(|value| match value {
            Value::Pair(sum, b) => match *sum {
                Value::Left(u) => Value::Left(Box::new(Value::Pair(u, b))),
                Value::Right(v) => Value::Right(Box::new(Value::Pair(v, b))),
                other => unreachable!("a sum, not {other:?}"),
            },
            other => unreachable!("a pair, not {other:?}"),
        })
    }
}

impl<A, const N: usize> Project<A, N> for StdCat {
    fn project(&self, index: usize) -> StdFn<[A; N], A> {
        StdFn::new(move |value| match value {
            Value::Array(mut items) => items.swap_remove(index),
            other => unreachable!("an array, not {other:?}"),
        })
    }
}

impl<A, B, const N: usize> Tabulate<A, B, N> for StdCat {
    fn tabulate(&self, fs: [StdFn<A, B>; N]) -> StdFn<A, [B; N]> {
        let fs = fs.map(|f| f.f);
        StdFn::new(move |value: Value| Value::Array(fs.iter().map(|f| f(value.clone())).collect()))
    }
}

impl<A, F> Fields<A, F> for StdCat {
    /// A struct's standard form is its fields'.
    fn repr_fields(&self) -> StdFn<A, F> {
        identity()
    }

    fn abst_fields(&self) -> StdFn<F, A> {
        identity()
    }
}

impl<A, S> Alternatives<A, S> for StdCat {
    /// An enum's standard form is its alternative's.
    fn repr_alternative(&self) -> StdFn<A, S> {
        identity()
    }

    fn abst_alternative(&self) -> StdFn<S, A> {
        identity()
    }
}

impl<A, B> Denote<A, B> for StdCat
where
    A: Stacked,
    B: Stacked,
{
    /// `unStd ∘ f ∘ toStd`.
    fn denote(&self, f: &StdFn<A, B>, a: A) -> B {
        B::from_value(f.call(a.into_value()))
    }
}
