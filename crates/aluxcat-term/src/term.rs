use alux_shape::Sum2;
use aluxcat_category::{
    Apply, Cartesian, Category, Closed, Cocartesian, Compose, Constant, Curry, Distl, Distr, Exl, Exr, Fork, Identity,
    Inl, Inr, It, Join, Terminal,
};
use core::fmt::{self, Debug, Display, Formatter};
use core::marker::PhantomData;
use serde::{Deserialize, Serialize};

/// The category whose morphisms are their own syntax.
#[derive(Clone, Copy, Debug, Default)]
pub struct TermCat;

/// A morphism written down: one primitive of the vocabulary, or a combinator over morphisms.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Term {
    /// `id`.
    Id,
    /// `g ∘ f`, holding `g` first.
    Compose(Box<Term>, Box<Term>),
    /// `exl`.
    Exl,
    /// `exr`.
    Exr,
    /// `f △ g`.
    Fork(Box<Term>, Box<Term>),
    /// `it`.
    It,
    /// `inl`.
    Inl,
    /// `inr`.
    Inr,
    /// `f ▽ g`.
    Join(Box<Term>, Box<Term>),
    /// `distl`.
    Distl,
    /// `distr`.
    Distr,
    /// `apply`.
    Apply,
    /// `curry f`.
    Curry(Box<Term>),
    /// `const b`, holding `b` as it is written in Rust.
    Const(String),
    /// `at i`: the component of an array at `i`.
    Project(usize),
    /// `[f₀, …]`: an array of morphisms from one source.
    Tabulate(Vec<Term>),
    /// `repr`: a value taken apart into its representation.
    Repr,
    /// `abst`: a value made from its representation.
    Abst,
    /// `delay a₀`, holding `a₀` as it is written in Rust.
    Delay(String),
    /// `feedback c₀ f`, holding `c₀` as it is written in Rust.
    Feedback(String, Box<Term>),
    /// A primitive of arithmetic, logic, comparison, or choice.
    Prim(Prim),
}

/// The primitives of [`aluxcat_num`], each written by its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Prim {
    /// `not`.
    Not,
    /// `and`.
    And,
    /// `or`.
    Or,
    /// `xor`.
    Xor,
    /// `if`.
    If,
    /// `equal`.
    Equal,
    /// `not_equal`.
    NotEqual,
    /// `less_than`.
    LessThan,
    /// `greater_than`.
    GreaterThan,
    /// `less_or_equal`.
    LessOrEqual,
    /// `greater_or_equal`.
    GreaterOrEqual,
    /// `min`.
    Min,
    /// `max`.
    Max,
    /// `negate`.
    Negate,
    /// `add`.
    Add,
    /// `sub`.
    Sub,
    /// `mul`.
    Mul,
    /// `recip`.
    Recip,
    /// `divide`.
    Divide,
    /// `exp`.
    Exp,
    /// `log`.
    Log,
    /// `sqrt`.
    Sqrt,
    /// `sin`.
    Sin,
    /// `cos`.
    Cos,
    /// `quot`.
    Quot,
    /// `rem`.
    Rem,
    /// `floor`.
    Floor,
    /// `ceiling`.
    Ceiling,
    /// `truncate`.
    Truncate,
    /// `convert`.
    Convert,
}

impl Prim {
    /// The name the primitive is written by.
    pub fn name(self) -> &'static str {
        match self {
            Prim::Not => "not",
            Prim::And => "and",
            Prim::Or => "or",
            Prim::Xor => "xor",
            Prim::If => "if",
            Prim::Equal => "equal",
            Prim::NotEqual => "not_equal",
            Prim::LessThan => "less_than",
            Prim::GreaterThan => "greater_than",
            Prim::LessOrEqual => "less_or_equal",
            Prim::GreaterOrEqual => "greater_or_equal",
            Prim::Min => "min",
            Prim::Max => "max",
            Prim::Negate => "negate",
            Prim::Add => "add",
            Prim::Sub => "sub",
            Prim::Mul => "mul",
            Prim::Recip => "recip",
            Prim::Divide => "divide",
            Prim::Exp => "exp",
            Prim::Log => "log",
            Prim::Sqrt => "sqrt",
            Prim::Sin => "sin",
            Prim::Cos => "cos",
            Prim::Quot => "quot",
            Prim::Rem => "rem",
            Prim::Floor => "floor",
            Prim::Ceiling => "ceiling",
            Prim::Truncate => "truncate",
            Prim::Convert => "convert",
        }
    }
}

/// A [`Term`] at the objects it relates: the morphism of [`TermCat`].
pub struct Typed<A, B> {
    term: Term,
    objects: PhantomData<fn(A) -> B>,
}

impl<A, B> Typed<A, B> {
    /// States that `term` relates `A` to `B`.
    pub fn new(term: Term) -> Self {
        Self { term, objects: PhantomData }
    }

    /// The term written down.
    pub fn term(&self) -> &Term {
        &self.term
    }

    /// The term, without its objects.
    pub fn into_term(self) -> Term {
        self.term
    }
}

impl<A, B> Clone for Typed<A, B> {
    fn clone(&self) -> Self {
        Self::new(self.term.clone())
    }
}

impl<A, B> PartialEq for Typed<A, B> {
    fn eq(&self, other: &Self) -> bool {
        self.term == other.term
    }
}

impl<A, B> Debug for Typed<A, B> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Debug::fmt(&self.term, f)
    }
}

impl<A, B> Display for Typed<A, B> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.term, f)
    }
}

/// Binding strength, as Haskell states it for `.`, `&&&`, and `|||`.
const COMPOSE: u8 = 9;
const FORK: u8 = 3;
const JOIN: u8 = 2;

impl Term {
    fn precedence(&self) -> u8 {
        match self {
            Term::Compose(..) => COMPOSE,
            Term::Fork(..) => FORK,
            Term::Join(..) => JOIN,
            Term::Curry(_) | Term::Const(_) | Term::Delay(_) | Term::Feedback(..) | Term::Project(_) => COMPOSE + 1,
            _ => u8::MAX,
        }
    }

    /// Writes the term, parenthesized when it binds looser than `context`.
    fn write_at(&self, f: &mut Formatter<'_>, context: u8) -> fmt::Result {
        let parens = self.precedence() < context;
        if parens {
            f.write_str("(")?;
        }
        match self {
            Term::Id => f.write_str("id")?,
            Term::Exl => f.write_str("exl")?,
            Term::Exr => f.write_str("exr")?,
            Term::It => f.write_str("it")?,
            Term::Inl => f.write_str("inl")?,
            Term::Inr => f.write_str("inr")?,
            Term::Distl => f.write_str("distl")?,
            Term::Distr => f.write_str("distr")?,
            Term::Apply => f.write_str("apply")?,
            Term::Prim(prim) => f.write_str(prim.name())?,
            Term::Repr => f.write_str("repr")?,
            Term::Project(index) => write!(f, "at {index}")?,
            Term::Tabulate(fs) => {
                f.write_str("[")?;
                for (i, g) in fs.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    g.write_at(f, 0)?;
                }
                f.write_str("]")?;
            }
            Term::Abst => f.write_str("abst")?,
            Term::Const(b) => write!(f, "const {b}")?,
            Term::Delay(initial) => write!(f, "delay {initial}")?,
            Term::Feedback(initial, body) => {
                write!(f, "feedback {initial} ")?;
                body.write_at(f, u8::MAX)?;
            }
            Term::Curry(g) => {
                f.write_str("curry ")?;
                g.write_at(f, u8::MAX)?;
            }
            // Composition is associative, so a chain of them is written without parentheses.
            Term::Compose(g, h) => {
                g.write_at(f, COMPOSE)?;
                f.write_str(" ∘ ")?;
                h.write_at(f, COMPOSE)?;
            }
            Term::Fork(g, h) => infix(f, g, " △ ", h, FORK)?,
            Term::Join(g, h) => infix(f, g, " ▽ ", h, JOIN)?,
        }
        if parens {
            f.write_str(")")?;
        }
        Ok(())
    }
}

/// Writes a right-associative infix operator: its right operand may be another of the same.
fn infix(f: &mut Formatter<'_>, left: &Term, op: &str, right: &Term, precedence: u8) -> fmt::Result {
    left.write_at(f, precedence + 1)?;
    f.write_str(op)?;
    right.write_at(f, precedence)
}

impl Display for Term {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.write_at(f, 0)
    }
}

fn boxed(term: Term) -> Box<Term> {
    Box::new(term)
}

impl Category for TermCat {
    type Hom<A, B> = Typed<A, B>;
}

impl Cartesian for TermCat {
    type Prod<A, B> = (A, B);
}

impl Cocartesian for TermCat {
    type Coprod<A, B> = Sum2<A, B>;
}

impl Terminal for TermCat {
    type Unit = ();
}

impl Closed for TermCat {
    type Exp<A, B> = fn(A) -> B;
}

impl<A> Identity<A> for TermCat {
    fn id(&self) -> Typed<A, A> {
        Typed::new(Term::Id)
    }
}

impl<A, B, C> Compose<A, B, C> for TermCat {
    fn compose(&self, g: Typed<B, C>, f: Typed<A, B>) -> Typed<A, C> {
        Typed::new(Term::Compose(boxed(g.term), boxed(f.term)))
    }
}

impl<A, B> Exl<A, B> for TermCat {
    fn exl(&self) -> Typed<(A, B), A> {
        Typed::new(Term::Exl)
    }
}

impl<A, B> Exr<A, B> for TermCat {
    fn exr(&self) -> Typed<(A, B), B> {
        Typed::new(Term::Exr)
    }
}

impl<A, C, D> Fork<A, C, D> for TermCat {
    fn fork(&self, f: Typed<A, C>, g: Typed<A, D>) -> Typed<A, (C, D)> {
        Typed::new(Term::Fork(boxed(f.term), boxed(g.term)))
    }
}

impl<A> It<A> for TermCat {
    fn it(&self) -> Typed<A, ()> {
        Typed::new(Term::It)
    }
}

impl<A, B> Inl<A, B> for TermCat {
    fn inl(&self) -> Typed<A, Sum2<A, B>> {
        Typed::new(Term::Inl)
    }
}

impl<A, B> Inr<A, B> for TermCat {
    fn inr(&self) -> Typed<B, Sum2<A, B>> {
        Typed::new(Term::Inr)
    }
}

impl<A, B, C> Join<A, B, C> for TermCat {
    fn join(&self, f: Typed<A, C>, g: Typed<B, C>) -> Typed<Sum2<A, B>, C> {
        Typed::new(Term::Join(boxed(f.term), boxed(g.term)))
    }
}

impl<A, U, V> Distl<A, U, V> for TermCat {
    fn distl(&self) -> Typed<(A, Sum2<U, V>), Sum2<(A, U), (A, V)>> {
        Typed::new(Term::Distl)
    }
}

impl<U, V, B> Distr<U, V, B> for TermCat {
    fn distr(&self) -> Typed<(Sum2<U, V>, B), Sum2<(U, B), (V, B)>> {
        Typed::new(Term::Distr)
    }
}

impl<A, B> Apply<A, B> for TermCat {
    fn apply(&self) -> Typed<(fn(A) -> B, A), B> {
        Typed::new(Term::Apply)
    }
}

impl<A, B, C> Curry<A, B, C> for TermCat {
    fn curry(&self, f: Typed<(A, B), C>) -> Typed<A, fn(B) -> C> {
        Typed::new(Term::Curry(boxed(f.term)))
    }
}

impl<A, B> Constant<A, B> for TermCat
where
    B: Debug,
{
    fn constant(&self, b: B) -> Typed<A, B> {
        Typed::new(Term::Const(format!("{b:?}")))
    }
}
