//! Coproducts: a value is the alternative it holds, and a change either changes that alternative or
//! switches to another, which it then holds as is.

use crate::{Change, Inc, IncCat};
use aluxcat_category::{Cocartesian, Distl, Distr, Inl, Inr, Join};
use std::rc::Rc;

/// A value of one of two alternatives, which is also its own change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice<A, B> {
    /// The left alternative; as a change of a left value, the change of it, and otherwise the
    /// left value switched to.
    Left(A),
    /// The right alternative, as `Left` is the left one.
    Right(B),
    /// The change that keeps a value as it is.
    Same,
}

impl<A, B> Change for Choice<A, B>
where
    A: Change,
    B: Change,
{
    fn apply(self, change: Self) -> Self {
        match (self, change) {
            (value, Choice::Same) => value,
            (Choice::Left(a), Choice::Left(da)) => Choice::Left(a.apply(da)),
            (Choice::Right(b), Choice::Right(db)) => Choice::Right(b.apply(db)),
            (_, switched) => switched,
        }
    }

    fn between(old: Self, new: Self) -> Self {
        match (old, new) {
            (Choice::Left(a), Choice::Left(b)) => Choice::Left(A::between(a, b)),
            (Choice::Right(a), Choice::Right(b)) => Choice::Right(B::between(a, b)),
            (_, new) => new,
        }
    }
}

impl Cocartesian for IncCat {
    type Coprod<A, B> = Choice<A, B>;
}

impl<A, B> Inl<A, B> for IncCat
where
    A: 'static,
    B: 'static,
{
    fn inl(&self) -> Inc<A, Choice<A, B>> {
        Inc::new(|a| (Choice::Left(a), Rc::new(Choice::Left)))
    }
}

impl<A, B> Inr<A, B> for IncCat
where
    A: 'static,
    B: 'static,
{
    fn inr(&self) -> Inc<B, Choice<A, B>> {
        Inc::new(|b| (Choice::Right(b), Rc::new(Choice::Right)))
    }
}

/// The branch held propagates a change of its alternative; a switch is the change between the value
/// before and the other branch's at the switched-to value.
impl<A, B, C> Join<A, B, C> for IncCat
where
    A: 'static,
    B: 'static,
    C: Change + 'static,
{
    fn join(&self, f: Inc<A, C>, g: Inc<B, C>) -> Inc<Choice<A, B>, C> {
        Inc::new(move |s: Choice<A, B>| {
            let (c, held) = match s {
                Choice::Left(a) => {
                    let (c, df) = f.at(a);
                    (c, Choice::Left(df))
                }
                Choice::Right(b) => {
                    let (c, dg) = g.at(b);
                    (c, Choice::Right(dg))
                }
                Choice::Same => unreachable!("a value holds an alternative; `Same` is only a change"),
            };
            let (before, f, g) = (c.clone(), f.clone(), g.clone());
            let propagate = Rc::new(move |ds: Choice<A, B>| match (&held, ds) {
                (_, Choice::Same) => C::between(before.clone(), before.clone()),
                (Choice::Left(df), Choice::Left(da)) => df(da),
                (Choice::Right(dg), Choice::Right(db)) => dg(db),
                (_, Choice::Left(a)) => C::between(before.clone(), f.at(a).0),
                (_, Choice::Right(b)) => C::between(before.clone(), g.at(b).0),
            });
            (c, propagate as Rc<dyn Fn(Choice<A, B>) -> C>)
        })
    }
}

impl<A, U, V> Distl<A, U, V> for IncCat
where
    A: Change + 'static,
    U: Change + 'static,
    V: Change + 'static,
{
    fn distl(&self) -> Inc<(A, Choice<U, V>), Choice<(A, U), (A, V)>> {
        Inc::new(|(a, s): (A, Choice<U, V>)| {
            let value = match s.clone() {
                Choice::Left(u) => Choice::Left((a.clone(), u)),
                Choice::Right(v) => Choice::Right((a.clone(), v)),
                Choice::Same => unreachable!("a value holds an alternative; `Same` is only a change"),
            };
            let (old, held) = (a, s);
            let propagate = Rc::new(move |(da, ds): (A, Choice<U, V>)| match (&held, ds) {
                (Choice::Left(u), Choice::Same) => Choice::Left((da, U::between(u.clone(), u.clone()))),
                (Choice::Right(v), Choice::Same) => Choice::Right((da, V::between(v.clone(), v.clone()))),
                (Choice::Same, _) => unreachable!("a value holds an alternative; `Same` is only a change"),
                (Choice::Left(_), Choice::Left(du)) => Choice::Left((da, du)),
                (Choice::Right(_), Choice::Right(dv)) => Choice::Right((da, dv)),
                (_, Choice::Left(u)) => Choice::Left((old.clone().apply(da), u)),
                (_, Choice::Right(v)) => Choice::Right((old.clone().apply(da), v)),
            });
            (value, propagate as Rc<dyn Fn((A, Choice<U, V>)) -> Choice<(A, U), (A, V)>>)
        })
    }
}

impl<U, V, B> Distr<U, V, B> for IncCat
where
    U: Change + 'static,
    V: Change + 'static,
    B: Change + 'static,
{
    fn distr(&self) -> Inc<(Choice<U, V>, B), Choice<(U, B), (V, B)>> {
        Inc::new(|(s, b): (Choice<U, V>, B)| {
            let value = match s.clone() {
                Choice::Left(u) => Choice::Left((u, b.clone())),
                Choice::Right(v) => Choice::Right((v, b.clone())),
                Choice::Same => unreachable!("a value holds an alternative; `Same` is only a change"),
            };
            let (old, held) = (b, s);
            let propagate = Rc::new(move |(ds, db): (Choice<U, V>, B)| match (&held, ds) {
                (Choice::Left(u), Choice::Same) => Choice::Left((U::between(u.clone(), u.clone()), db)),
                (Choice::Right(v), Choice::Same) => Choice::Right((V::between(v.clone(), v.clone()), db)),
                (Choice::Same, _) => unreachable!("a value holds an alternative; `Same` is only a change"),
                (Choice::Left(_), Choice::Left(du)) => Choice::Left((du, db)),
                (Choice::Right(_), Choice::Right(dv)) => Choice::Right((dv, db)),
                (_, Choice::Left(u)) => Choice::Left((u, old.clone().apply(db))),
                (_, Choice::Right(v)) => Choice::Right((v, old.clone().apply(db))),
            });
            (value, propagate as Rc<dyn Fn((Choice<U, V>, B)) -> Choice<(U, B), (V, B)>>)
        })
    }
}
