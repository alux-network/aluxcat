use crate::Value;
use core::fmt::{self, Debug, Display, Formatter};
use core::marker::PhantomData;

/// A primitive operation: it pops its argument and pushes its result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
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
    /// `quot`.
    Quot,
    /// `rem`.
    Rem,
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
    /// `floor`.
    Floor,
    /// `ceiling`.
    Ceiling,
    /// `truncate`.
    Truncate,
    /// `to_int`.
    ToInt,
    /// `to_num`.
    ToNum,
}

/// One instruction of the machine. Each acts on the top of the stack.
#[derive(Clone, Debug, PartialEq)]
pub enum Instr {
    /// `[a] → [a a]`.
    Dup,
    /// `[a b] → [b a]`.
    Swap,
    /// `[a] → []`.
    Pop,
    /// `[] → [v]`.
    Push(Value),
    /// `[(a, b)] → [a]`.
    Exl,
    /// `[(a, b)] → [b]`.
    Exr,
    /// `[a b] → [(a, b)]`.
    Pair,
    /// `[a] → [inl a]`.
    Inl,
    /// `[b] → [inr b]`.
    Inr,
    /// `[inl a] → left [a]`, `[inr b] → right [b]`.
    Branch(Vec<Instr>, Vec<Instr>),
    /// `[(a, inl u)] → [inl (a, u)]`, and on the right alike.
    Distl,
    /// `[(inl u, b)] → [inl (u, b)]`, and on the right alike.
    Distr,
    /// `[xs] → [xs[i]]`.
    At(usize),
    /// `[x₀ … xₙ₋₁] → [[x₀, …, xₙ₋₁]]`.
    Gather(usize),
    /// `[a] → [closure(code, a)]`: a function value capturing `a`, whose code takes `(a, b)`.
    Curry(Vec<Instr>),
    /// `[(closure(code, a), b)] → code [(a, b)]`.
    Apply,
    /// A primitive on the top value.
    Op(Op),
}

/// A program taking an `A` on top of the stack to a `B` in its place: the morphism of [`StackCat`](crate::StackCat).
pub struct Program<A, B> {
    code: Vec<Instr>,
    objects: PhantomData<fn(A) -> B>,
}

impl<A, B> Program<A, B> {
    /// The program running `code`.
    pub fn new(code: Vec<Instr>) -> Self {
        Self { code, objects: PhantomData }
    }

    /// The instructions.
    pub fn code(&self) -> &[Instr] {
        &self.code
    }

    /// The instructions, without the objects.
    pub fn into_code(self) -> Vec<Instr> {
        self.code
    }
}

impl<A, B> Clone for Program<A, B> {
    fn clone(&self) -> Self {
        Self::new(self.code.clone())
    }
}

impl<A, B> Debug for Program<A, B> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Debug::fmt(&self.code, f)
    }
}

impl<A, B> Display for Program<A, B> {
    /// One instruction per line, a branch's arms indented.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        list(f, &self.code, 0)
    }
}

fn list(f: &mut Formatter<'_>, code: &[Instr], depth: usize) -> fmt::Result {
    let indent = "  ".repeat(depth);
    for instr in code {
        match instr {
            Instr::Branch(left, right) => {
                writeln!(f, "{indent}left:")?;
                list(f, left, depth + 1)?;
                writeln!(f, "{indent}right:")?;
                list(f, right, depth + 1)?;
            }
            Instr::Curry(code) => {
                writeln!(f, "{indent}curry:")?;
                list(f, code, depth + 1)?;
            }
            Instr::Push(value) => writeln!(f, "{indent}push {value:?}")?,
            Instr::At(i) => writeln!(f, "{indent}at {i}")?,
            Instr::Gather(n) => writeln!(f, "{indent}gather {n}")?,
            Instr::Op(op) => writeln!(f, "{indent}{}", format!("{op:?}").to_lowercase())?,
            other => writeln!(f, "{indent}{}", format!("{other:?}").to_lowercase())?,
        }
    }
    Ok(())
}
