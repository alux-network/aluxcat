use crate::Instr;
use alux_shape::Sum2;

/// A value on the machine's stack.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// `()`.
    Unit,
    /// A truth value.
    Bool(bool),
    /// An integer.
    Int(i64),
    /// A float.
    Num(f64),
    /// A pair.
    Pair(Box<Value>, Box<Value>),
    /// The left alternative of a sum.
    Left(Box<Value>),
    /// The right alternative of a sum.
    Right(Box<Value>),
    /// An array.
    Array(Vec<Value>),
    /// A function value: code taking `(captured, argument)` to the result, with what it captured.
    Closure(Vec<Instr>, Box<Value>),
}

/// Which scalar a number converts to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scalar {
    /// To `Value::Int`.
    Int,
    /// To `Value::Num`.
    Num,
}

/// A Rust value as a machine value, and back: the objects of [`StackCat`](crate::StackCat).
pub trait Stacked {
    /// The scalar the value is, when it is a number.
    const SCALAR: Option<Scalar>;

    /// The machine value.
    fn into_value(self) -> Value;

    /// The Rust value, from what the machine left.
    fn from_value(value: Value) -> Self;
}

impl Stacked for () {
    const SCALAR: Option<Scalar> = None;

    fn into_value(self) -> Value {
        Value::Unit
    }

    fn from_value(_: Value) -> Self {}
}

impl Stacked for bool {
    const SCALAR: Option<Scalar> = None;

    fn into_value(self) -> Value {
        Value::Bool(self)
    }

    fn from_value(value: Value) -> Self {
        let Value::Bool(b) = value else { panic!("a truth value, not {value:?}") };
        b
    }
}

impl Stacked for i64 {
    const SCALAR: Option<Scalar> = Some(Scalar::Int);

    fn into_value(self) -> Value {
        Value::Int(self)
    }

    fn from_value(value: Value) -> Self {
        let Value::Int(n) = value else { panic!("an integer, not {value:?}") };
        n
    }
}

impl Stacked for f64 {
    const SCALAR: Option<Scalar> = Some(Scalar::Num);

    fn into_value(self) -> Value {
        Value::Num(self)
    }

    fn from_value(value: Value) -> Self {
        let Value::Num(x) = value else { panic!("a float, not {value:?}") };
        x
    }
}

impl<A, B> Stacked for (A, B)
where
    A: Stacked,
    B: Stacked,
{
    const SCALAR: Option<Scalar> = None;

    fn into_value(self) -> Value {
        Value::Pair(Box::new(self.0.into_value()), Box::new(self.1.into_value()))
    }

    fn from_value(value: Value) -> Self {
        let Value::Pair(a, b) = value else { panic!("a pair, not {value:?}") };
        (A::from_value(*a), B::from_value(*b))
    }
}

impl<A, B> Stacked for Sum2<A, B>
where
    A: Stacked,
    B: Stacked,
{
    const SCALAR: Option<Scalar> = None;

    fn into_value(self) -> Value {
        match self {
            Sum2::A(a) => Value::Left(Box::new(a.into_value())),
            Sum2::B(b) => Value::Right(Box::new(b.into_value())),
        }
    }

    fn from_value(value: Value) -> Self {
        match value {
            Value::Left(a) => Sum2::A(A::from_value(*a)),
            Value::Right(b) => Sum2::B(B::from_value(*b)),
            other => panic!("a sum, not {other:?}"),
        }
    }
}

impl<A, const N: usize> Stacked for [A; N]
where
    A: Stacked,
{
    const SCALAR: Option<Scalar> = None;

    fn into_value(self) -> Value {
        Value::Array(self.into_iter().map(Stacked::into_value).collect())
    }

    fn from_value(value: Value) -> Self {
        let Value::Array(items) = value else { panic!("an array, not {value:?}") };
        let mut items = items.into_iter();
        core::array::from_fn(|_| A::from_value(items.next().expect("an array of its length")))
    }
}
