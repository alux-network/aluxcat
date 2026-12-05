use crate::{Instr, Op, Program, Stacked, Value};
use alux_shape::Sum2;
use aluxcat_array::{Indexed, Project, Tabulate};
use aluxcat_category::{
    Apply, Cartesian, Category, Closed, Cocartesian, Compose, Constant, Curry, Denote, Distl, Distr, Exl, Exr, Fork,
    Identity, Inl, Inr, It, Join, Terminal,
};
use aluxcat_rep::{Alternatives, Fields};

/// The category whose morphisms are stack machine programs, concat's `StackVM`: a morphism from `A` to `B` replaces
/// an `A` on top of the stack by a `B`, and leaves the rest of the stack as it was.
#[derive(Clone, Copy, Debug, Default)]
pub struct StackCat;

/// Runs `code` on `stack`.
///
/// # Panics
///
/// When the stack does not hold what an instruction takes, which a program built through [`StackCat`] rules out.
pub fn run(code: &[Instr], stack: &mut Vec<Value>) {
    let pop = |stack: &mut Vec<Value>| stack.pop().expect("a value on the stack");
    for instr in code {
        match instr {
            Instr::Dup => {
                let top = stack.last().expect("a value on the stack").clone();
                stack.push(top);
            }
            Instr::Swap => {
                let n = stack.len();
                stack.swap(n - 1, n - 2);
            }
            Instr::Pop => {
                pop(stack);
            }
            Instr::Push(value) => stack.push(value.clone()),
            Instr::Exl | Instr::Exr => {
                let Value::Pair(a, b) = pop(stack) else { panic!("a pair") };
                stack.push(if *instr == Instr::Exl { *a } else { *b });
            }
            Instr::Pair => {
                let (b, a) = (pop(stack), pop(stack));
                stack.push(Value::Pair(Box::new(a), Box::new(b)));
            }
            Instr::Inl => {
                let a = pop(stack);
                stack.push(Value::Left(Box::new(a)));
            }
            Instr::Inr => {
                let b = pop(stack);
                stack.push(Value::Right(Box::new(b)));
            }
            Instr::Branch(left, right) => match pop(stack) {
                Value::Left(a) => {
                    stack.push(*a);
                    run(left, stack);
                }
                Value::Right(b) => {
                    stack.push(*b);
                    run(right, stack);
                }
                other => panic!("a sum, not {other:?}"),
            },
            Instr::Distl => {
                let Value::Pair(a, sum) = pop(stack) else { panic!("a pair") };
                stack.push(match *sum {
                    Value::Left(u) => Value::Left(Box::new(Value::Pair(a, u))),
                    Value::Right(v) => Value::Right(Box::new(Value::Pair(a, v))),
                    other => panic!("a sum, not {other:?}"),
                });
            }
            Instr::Distr => {
                let Value::Pair(sum, b) = pop(stack) else { panic!("a pair") };
                stack.push(match *sum {
                    Value::Left(u) => Value::Left(Box::new(Value::Pair(u, b))),
                    Value::Right(v) => Value::Right(Box::new(Value::Pair(v, b))),
                    other => panic!("a sum, not {other:?}"),
                });
            }
            Instr::At(i) => {
                let Value::Array(mut items) = pop(stack) else { panic!("an array") };
                stack.push(items.swap_remove(*i));
            }
            Instr::Gather(n) => {
                let items = stack.split_off(stack.len() - n);
                stack.push(Value::Array(items));
            }
            Instr::Curry(code) => {
                let captured = pop(stack);
                stack.push(Value::Closure(code.clone(), Box::new(captured)));
            }
            Instr::Apply => {
                let Value::Pair(f, b) = pop(stack) else { panic!("a pair") };
                let Value::Closure(code, a) = *f else { panic!("a function value") };
                stack.push(Value::Pair(a, b));
                run(&code, stack);
            }
            Instr::Op(op) => {
                let argument = pop(stack);
                stack.push(crate::number::apply(*op, argument));
            }
        }
    }
}

pub(crate) fn op<A, B>(op: Op) -> Program<A, B> {
    Program::new(vec![Instr::Op(op)])
}

impl Category for StackCat {
    type Hom<A, B> = Program<A, B>;
}

impl Cartesian for StackCat {
    type Prod<A, B> = (A, B);
}

impl Cocartesian for StackCat {
    type Coprod<A, B> = Sum2<A, B>;
}

impl Closed for StackCat {
    type Exp<A, B> = Program<A, B>;
}

impl Terminal for StackCat {
    type Unit = ();
}

impl Indexed for StackCat {
    type Arr<A, const N: usize> = [A; N];
}

impl<A> Identity<A> for StackCat {
    /// No instructions.
    fn id(&self) -> Program<A, A> {
        Program::new(Vec::new())
    }
}

impl<A, B, C> Compose<A, B, C> for StackCat {
    /// `f`'s instructions, then `g`'s.
    fn compose(&self, g: Program<B, C>, f: Program<A, B>) -> Program<A, C> {
        Program::new(f.into_code().into_iter().chain(g.into_code()).collect())
    }
}

impl<A, B> Exl<A, B> for StackCat {
    fn exl(&self) -> Program<(A, B), A> {
        Program::new(vec![Instr::Exl])
    }
}

impl<A, B> Exr<A, B> for StackCat {
    fn exr(&self) -> Program<(A, B), B> {
        Program::new(vec![Instr::Exr])
    }
}

impl<A, C, D> Fork<A, C, D> for StackCat {
    /// `dup; f; swap; g; pair`.
    fn fork(&self, f: Program<A, C>, g: Program<A, D>) -> Program<A, (C, D)> {
        let mut code = vec![Instr::Dup];
        code.extend(f.into_code());
        code.push(Instr::Swap);
        code.extend(g.into_code());
        code.push(Instr::Pair);
        Program::new(code)
    }
}

impl<A> It<A> for StackCat {
    /// `pop; push ()`.
    fn it(&self) -> Program<A, ()> {
        Program::new(vec![Instr::Pop, Instr::Push(Value::Unit)])
    }
}

impl<A, B> Constant<A, B> for StackCat
where
    B: Stacked,
{
    /// `pop; push b`.
    fn constant(&self, b: B) -> Program<A, B> {
        Program::new(vec![Instr::Pop, Instr::Push(b.into_value())])
    }
}

impl<A, B> Inl<A, B> for StackCat {
    fn inl(&self) -> Program<A, Sum2<A, B>> {
        Program::new(vec![Instr::Inl])
    }
}

impl<A, B> Inr<A, B> for StackCat {
    fn inr(&self) -> Program<B, Sum2<A, B>> {
        Program::new(vec![Instr::Inr])
    }
}

impl<A, B, C> Join<A, B, C> for StackCat {
    /// A branch on the alternative.
    fn join(&self, f: Program<A, C>, g: Program<B, C>) -> Program<Sum2<A, B>, C> {
        Program::new(vec![Instr::Branch(f.into_code(), g.into_code())])
    }
}

impl<A, U, V> Distl<A, U, V> for StackCat {
    fn distl(&self) -> Program<(A, Sum2<U, V>), Sum2<(A, U), (A, V)>> {
        Program::new(vec![Instr::Distl])
    }
}

impl<U, V, B> Distr<U, V, B> for StackCat {
    fn distr(&self) -> Program<(Sum2<U, V>, B), Sum2<(U, B), (V, B)>> {
        Program::new(vec![Instr::Distr])
    }
}

impl<A, B> Apply<A, B> for StackCat {
    /// `apply`: runs the function value's code on what it captured and the argument.
    fn apply(&self) -> Program<(Program<A, B>, A), B> {
        Program::new(vec![Instr::Apply])
    }
}

impl<A, B, C> Curry<A, B, C> for StackCat {
    /// `curry f`: a function value capturing the input, running `f` when applied.
    fn curry(&self, f: Program<(A, B), C>) -> Program<A, Program<B, C>> {
        Program::new(vec![Instr::Curry(f.into_code())])
    }
}

impl<A, F> Fields<A, F> for StackCat {
    /// A struct is on the stack as its fields, so taking it apart is no instruction.
    fn repr_fields(&self) -> Program<A, F> {
        Program::new(Vec::new())
    }

    /// Nor is making it.
    fn abst_fields(&self) -> Program<F, A> {
        Program::new(Vec::new())
    }
}

impl<A, S> Alternatives<A, S> for StackCat {
    /// An enum is on the stack as its alternative, so taking it apart is no instruction.
    fn repr_alternative(&self) -> Program<A, S> {
        Program::new(Vec::new())
    }

    /// Nor is making it.
    fn abst_alternative(&self) -> Program<S, A> {
        Program::new(Vec::new())
    }
}

impl<A, const N: usize> Project<A, N> for StackCat {
    fn project(&self, index: usize) -> Program<[A; N], A> {
        Program::new(vec![Instr::At(index)])
    }
}

impl<A, B, const N: usize> Tabulate<A, B, N> for StackCat {
    /// `dup; fᵢ; swap` for each `fᵢ`, then `pop; gather N`.
    fn tabulate(&self, fs: [Program<A, B>; N]) -> Program<A, [B; N]> {
        let mut code = Vec::new();
        for f in fs {
            code.push(Instr::Dup);
            code.extend(f.into_code());
            code.push(Instr::Swap);
        }
        code.extend([Instr::Pop, Instr::Gather(N)]);
        Program::new(code)
    }
}

impl<A, B> Denote<A, B> for StackCat
where
    A: Stacked,
    B: Stacked,
{
    /// Runs the program on a stack holding `a` alone.
    fn denote(&self, f: &Program<A, B>, a: A) -> B {
        let mut stack = vec![a.into_value()];
        run(f.code(), &mut stack);
        B::from_value(stack.pop().expect("the program's result"))
    }
}
