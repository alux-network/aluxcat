//! Converted functions compiled to stack machine programs and run, against the functions they were converted from.

// The functions exercise each conversion, not idiomatic Rust, and must agree exactly.
#![allow(clippy::float_cmp, clippy::cast_precision_loss, clippy::comparison_chain, clippy::bool_to_int_with_if)]

use alux_shape::Sum2;
use aluxcat_category::{Denote as _, cat};
use aluxcat_stack::{Instr, Scalar, StackCat, Stacked, Value};

#[cat]
fn magnitude(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

#[cat]
fn sign(x: i64) -> i64 {
    if x < 0 {
        -1
    } else if x == 0 {
        0
    } else {
        1
    }
}

#[cat]
fn digits(n: i64) -> (i64, i64) {
    (n / 10, n % 10)
}

#[cat]
fn mean(xs: [f64; 4]) -> f64 {
    xs.into_iter().sum::<f64>() / 4.0
}

#[cat]
fn scaled(n: i64, k: f64) -> f64 {
    n as f64 * k
}

#[test]
fn programs_run_as_the_functions() {
    for (x, y) in [(3.0, 4.0), (0.5, -1.0)] {
        assert_eq!(StackCat.denote(&StackCat.magnitude(), (x, y)), magnitude(x, y));
    }
    for n in [-7, 0, 12, -123] {
        assert_eq!(StackCat.denote(&StackCat.sign(), n), sign(n));
        assert_eq!(StackCat.denote(&StackCat.digits(), n), digits(n));
        assert_eq!(StackCat.denote(&StackCat.scaled(), (n, 0.5)), scaled(n, 0.5));
    }
    let xs = [1.0, 2.5, -4.0, 8.0];
    assert_eq!(StackCat.denote(&StackCat.mean(), xs), mean(xs));
}

#[test]
fn a_program_lists_its_instructions() {
    let listing = StackCat.magnitude().to_string();
    assert!(listing.starts_with("dup\n"), "{listing}");
    assert!(listing.ends_with("add\nsqrt\n"), "{listing}");
}

/// A point in the plane.
#[cat]
#[derive(Clone, Copy, Debug, PartialEq, alux_shape::Shape)]
struct Point {
    x: f64,
    y: f64,
}

/// A point is on the stack as its fields.
impl Stacked for Point {
    const SCALAR: Option<Scalar> = None;

    fn into_value(self) -> Value {
        (self.x, self.y).into_value()
    }

    fn from_value(value: Value) -> Self {
        let (x, y) = <(f64, f64)>::from_value(value);
        Point { x, y }
    }
}

#[cat]
fn swapped(p: Point) -> Point {
    Point { x: p.y, y: p.x }
}

#[cat]
fn scaled_twice(x: f64) -> f64 {
    let f = |y: f64| y * x;
    let g = f;
    g(2.0) + g(x)
}

#[test]
fn a_struct_is_its_fields() {
    let p = Point { x: 1.5, y: -2.0 };
    assert_eq!(StackCat.denote(&StackCat.swapped(), p), swapped(p));
}

#[test]
fn a_closure_is_a_value_on_the_stack() {
    let program = StackCat.scaled_twice();
    assert!(program.code().iter().any(|instr| matches!(instr, Instr::Curry(_))), "{program}");
    for x in [-1.0, 0.5, 3.0] {
        assert_eq!(StackCat.denote(&program, x), scaled_twice(x));
    }
}

/// A reading, perhaps missing.
#[cat]
#[derive(Clone, Copy, Debug, PartialEq, alux_shape::Shape)]
enum Reading {
    Missing,
    Celsius(f64),
}

/// A reading is on the stack as its alternative.
impl Stacked for Reading {
    const SCALAR: Option<Scalar> = None;

    fn into_value(self) -> Value {
        match self {
            Reading::Missing => Sum2::<(), f64>::A(()).into_value(),
            Reading::Celsius(c) => Sum2::<(), f64>::B(c).into_value(),
        }
    }

    fn from_value(value: Value) -> Self {
        match Sum2::<(), f64>::from_value(value) {
            Sum2::A(()) => Reading::Missing,
            Sum2::B(c) => Reading::Celsius(c),
        }
    }
}

#[cat]
fn or_freezing(r: Reading) -> f64 {
    match r {
        Reading::Missing => 0.0,
        Reading::Celsius(c) => c,
    }
}

#[test]
fn an_enum_is_its_alternative() {
    for r in [Reading::Missing, Reading::Celsius(21.5)] {
        assert_eq!(StackCat.denote(&StackCat.or_freezing(), r), or_freezing(r));
    }
}
