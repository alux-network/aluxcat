//! Solving a converted predicate for its inputs, with a solver that answers as z3 does.

// The predicates compare exactly, as the solver does.
#![allow(clippy::float_cmp)]

use aluxcat_category::cat;
use aluxcat_circuit::CircuitCat;
use aluxcat_smt::{SatisfyExt as _, Value};

#[cat]
fn escapes(x: f64, low: f64, high: f64) -> bool {
    let y = x.max(low).min(high);
    low <= high && (y < low || y > high)
}

#[cat]
fn root(x: f64) -> bool {
    x * x == 2.25 && x < 0.0
}

#[test]
fn the_script_asks_for_the_inputs() {
    let script = CircuitCat.root().graph().satisfy_script().unwrap();
    assert!(script.ends_with("(assert o0)\n(check-sat)\n(get-value (i0))\n"), "{script}");
}

#[test]
fn a_model_comes_back_as_values() {
    let solver = |_: &str| Ok("sat\n((i0 (- (/ 3.0 2.0))))\n".to_owned());
    let found = CircuitCat.root().graph().satisfy(&solver).unwrap();
    assert_eq!(found, Some(vec![Value::Number(-1.5)]));
    assert!(root(-1.5));
}

#[test]
fn unsat_means_no_inputs() {
    let solver = |_: &str| Ok("unsat\n".to_owned());
    assert_eq!(CircuitCat.escapes().graph().satisfy(&solver).unwrap(), None);
    assert!(!escapes(5.0, 0.0, 1.0));
}

#[test]
fn a_function_that_is_not_a_predicate_is_refused() {
    #[cat]
    fn double(x: f64) -> f64 {
        x + x
    }
    let solver = |_: &str| Ok("sat".to_owned());
    assert!(CircuitCat.double().graph().satisfy(&solver).is_err());
    assert_eq!(double(1.0), 2.0);
}

#[cat]
fn split(n: i64) -> bool {
    n % 7 == -4 && n < 0
}

#[test]
fn an_integer_model_comes_back_as_an_integer() {
    let solver = |_: &str| Ok("sat\n((i0 (- 4)))\n".to_owned());
    assert_eq!(CircuitCat.split().graph().satisfy(&solver).unwrap(), Some(vec![Value::Integer(-4)]));
    assert!(split(-4));
}
