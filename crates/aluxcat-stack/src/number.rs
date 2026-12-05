use crate::machine::op;
use crate::{Op, Program, Scalar, StackCat, Stacked, Value};
use aluxcat_num::{
    Boolean, Conditional, Convert, Equality, Floating, Fractional, Integral, Logic, MinMax, Num, Order, RealFrac, Truth,
};
use core::cmp::Ordering;

/// The two values of a pair argument.
fn operands(argument: Value) -> (Value, Value) {
    let Value::Pair(a, b) = argument else { panic!("a pair, not {argument:?}") };
    (*a, *b)
}

fn compare(a: &Value, b: &Value) -> Option<Ordering> {
    match (a, b) {
        (Value::Int(a), Value::Int(b)) => a.partial_cmp(b),
        (Value::Num(a), Value::Num(b)) => a.partial_cmp(b),
        (Value::Bool(a), Value::Bool(b)) => a.partial_cmp(b),
        _ => None,
    }
}

fn arithmetic(a: Value, b: Value, int: fn(i64, i64) -> i64, num: fn(f64, f64) -> f64) -> Value {
    match (a, b) {
        (Value::Int(a), Value::Int(b)) => Value::Int(int(a, b)),
        (Value::Num(a), Value::Num(b)) => Value::Num(num(a, b)),
        (a, b) => panic!("two numbers of one kind, not {a:?} and {b:?}"),
    }
}

fn float(value: &Value, f: fn(f64) -> f64) -> Value {
    let Value::Num(x) = *value else { panic!("a float, not {value:?}") };
    Value::Num(f(x))
}

fn logic(argument: Value, f: fn(bool, bool) -> bool) -> Value {
    let (Value::Bool(a), Value::Bool(b)) = operands(argument) else { panic!("two truth values") };
    Value::Bool(f(a, b))
}

/// What `op` answers for `argument`.
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
pub(crate) fn apply(op: Op, argument: Value) -> Value {
    let ordered = |argument: Value, test: fn(Ordering) -> bool| {
        let (a, b) = operands(argument);
        Value::Bool(compare(&a, &b).is_some_and(test))
    };
    match op {
        Op::Not => {
            let Value::Bool(b) = argument else { panic!("a truth value") };
            Value::Bool(!b)
        }
        Op::And => logic(argument, |a, b| a && b),
        Op::Or => logic(argument, |a, b| a || b),
        Op::Xor => logic(argument, |a, b| a ^ b),
        Op::If => {
            let (condition, branches) = operands(argument);
            let (then, otherwise) = operands(branches);
            if condition == Value::Bool(true) { then } else { otherwise }
        }
        Op::Equal => {
            let (a, b) = operands(argument);
            Value::Bool(a == b)
        }
        Op::NotEqual => {
            let (a, b) = operands(argument);
            Value::Bool(a != b)
        }
        Op::LessThan => ordered(argument, Ordering::is_lt),
        Op::GreaterThan => ordered(argument, Ordering::is_gt),
        Op::LessOrEqual => ordered(argument, Ordering::is_le),
        Op::GreaterOrEqual => ordered(argument, Ordering::is_ge),
        Op::Min | Op::Max => {
            let (a, b) = operands(argument);
            let first = compare(&a, &b).is_some_and(if op == Op::Min { Ordering::is_le } else { Ordering::is_ge });
            if first { a } else { b }
        }
        Op::Negate => match argument {
            Value::Int(n) => Value::Int(-n),
            Value::Num(x) => Value::Num(-x),
            other => panic!("a number, not {other:?}"),
        },
        Op::Add => {
            let (a, b) = operands(argument);
            arithmetic(a, b, |a, b| a + b, |a, b| a + b)
        }
        Op::Sub => {
            let (a, b) = operands(argument);
            arithmetic(a, b, |a, b| a - b, |a, b| a - b)
        }
        Op::Mul => {
            let (a, b) = operands(argument);
            arithmetic(a, b, |a, b| a * b, |a, b| a * b)
        }
        Op::Divide | Op::Quot => {
            let (a, b) = operands(argument);
            arithmetic(a, b, |a, b| a / b, |a, b| a / b)
        }
        Op::Rem => {
            let (a, b) = operands(argument);
            arithmetic(a, b, |a, b| a % b, |a, b| a % b)
        }
        Op::Recip => float(&argument, f64::recip),
        Op::Exp => float(&argument, f64::exp),
        Op::Log => float(&argument, f64::ln),
        Op::Sqrt => float(&argument, f64::sqrt),
        Op::Sin => float(&argument, f64::sin),
        Op::Cos => float(&argument, f64::cos),
        Op::Floor => float(&argument, f64::floor),
        Op::Ceiling => float(&argument, f64::ceil),
        Op::Truncate => float(&argument, f64::trunc),
        Op::ToInt => match argument {
            Value::Int(n) => Value::Int(n),
            Value::Num(x) => Value::Int(x as i64),
            other => panic!("a number, not {other:?}"),
        },
        Op::ToNum => match argument {
            Value::Int(n) => Value::Num(n as f64),
            Value::Num(x) => Value::Num(x),
            other => panic!("a number, not {other:?}"),
        },
    }
}

impl Boolean for StackCat {
    type Bool = bool;
}

impl Truth for StackCat {
    fn truth(&self, value: bool) -> bool {
        value
    }
}

impl Logic for StackCat {
    fn not(&self) -> Program<bool, bool> {
        op(Op::Not)
    }

    fn and(&self) -> Program<(bool, bool), bool> {
        op(Op::And)
    }

    fn or(&self) -> Program<(bool, bool), bool> {
        op(Op::Or)
    }

    fn xor(&self) -> Program<(bool, bool), bool> {
        op(Op::Xor)
    }
}

impl<A> Conditional<A> for StackCat {
    fn if_then_else(&self) -> Program<(bool, (A, A)), A> {
        op(Op::If)
    }
}

impl<A> Equality<A> for StackCat {
    fn equal(&self) -> Program<(A, A), bool> {
        op(Op::Equal)
    }

    fn not_equal(&self) -> Program<(A, A), bool> {
        op(Op::NotEqual)
    }
}

impl<A> Order<A> for StackCat {
    fn less_than(&self) -> Program<(A, A), bool> {
        op(Op::LessThan)
    }

    fn greater_than(&self) -> Program<(A, A), bool> {
        op(Op::GreaterThan)
    }

    fn less_or_equal(&self) -> Program<(A, A), bool> {
        op(Op::LessOrEqual)
    }

    fn greater_or_equal(&self) -> Program<(A, A), bool> {
        op(Op::GreaterOrEqual)
    }
}

impl<A> MinMax<A> for StackCat {
    fn min(&self) -> Program<(A, A), A> {
        op(Op::Min)
    }

    fn max(&self) -> Program<(A, A), A> {
        op(Op::Max)
    }
}

impl<A> Num<A> for StackCat {
    fn negate(&self) -> Program<A, A> {
        op(Op::Negate)
    }

    fn add(&self) -> Program<(A, A), A> {
        op(Op::Add)
    }

    fn sub(&self) -> Program<(A, A), A> {
        op(Op::Sub)
    }

    fn mul(&self) -> Program<(A, A), A> {
        op(Op::Mul)
    }
}

impl<A> Fractional<A> for StackCat {
    fn recip(&self) -> Program<A, A> {
        op(Op::Recip)
    }

    fn divide(&self) -> Program<(A, A), A> {
        op(Op::Divide)
    }
}

impl<A> Floating<A> for StackCat {
    fn exp(&self) -> Program<A, A> {
        op(Op::Exp)
    }

    fn log(&self) -> Program<A, A> {
        op(Op::Log)
    }

    fn sqrt(&self) -> Program<A, A> {
        op(Op::Sqrt)
    }

    fn sin(&self) -> Program<A, A> {
        op(Op::Sin)
    }

    fn cos(&self) -> Program<A, A> {
        op(Op::Cos)
    }
}

impl<A> Integral<A> for StackCat {
    fn quot(&self) -> Program<(A, A), A> {
        op(Op::Quot)
    }

    fn rem(&self) -> Program<(A, A), A> {
        op(Op::Rem)
    }
}

impl<A> RealFrac<A> for StackCat {
    fn floor(&self) -> Program<A, A> {
        op(Op::Floor)
    }

    fn ceiling(&self) -> Program<A, A> {
        op(Op::Ceiling)
    }

    fn truncate(&self) -> Program<A, A> {
        op(Op::Truncate)
    }
}

impl<A, B> Convert<A, B> for StackCat
where
    B: Stacked,
{
    /// To the scalar `B` is.
    fn convert(&self) -> Program<A, B> {
        match B::SCALAR {
            Some(Scalar::Int) => op(Op::ToInt),
            Some(Scalar::Num) => op(Op::ToNum),
            None => panic!("a conversion to a number"),
        }
    }
}
