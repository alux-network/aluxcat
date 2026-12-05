//! Converted functions written as SMT-LIB definitions.

// Each function is converted to be written as code; its plain Rust form is not called here.
#![allow(dead_code)]

use aluxcat_category::cat;
use aluxcat_circuit::CircuitCat;
use aluxcat_smt::{SmtExt as _, Stateful};

#[cat]
fn clamp(x: f64, low: f64, high: f64) -> f64 {
    x.max(low).min(high)
}

#[cat]
fn magnitude(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

#[cat]
fn running_sum(x: i64, #[state(0)] total: i64) -> (i64, i64) {
    let sum = total + x;
    (sum, sum)
}

#[test]
fn a_function_is_one_definition_per_component() {
    assert_eq!(
        CircuitCat.clamp().graph().smt().unwrap(),
        "(declare-const i0 Real)
(declare-const i1 Real)
(declare-const i2 Real)
(define-fun n1 () Real (ite (>= i0 i1) i0 i1))
(define-fun n2 () Real (ite (<= n1 i2) n1 i2))
(define-fun o0 () Real n2)
"
    );
}

#[test]
fn an_elementary_function_is_declared_once_and_left_uninterpreted() {
    let smt = CircuitCat.magnitude().graph().smt().unwrap();
    assert_eq!(smt.matches("(declare-fun sqrt (Real) Real)").count(), 1, "{smt}");
    assert!(smt.contains("(define-fun n4 () Real (sqrt n3))"), "{smt}");
}

#[test]
fn a_register_has_no_smt_step() {
    assert_eq!(CircuitCat.running_sum().graph().smt(), Err(Stateful("state 0".to_owned())));
}

// `as` is the conversion the macro reads.
#[allow(clippy::cast_lossless)]
#[cat]
fn digits(n: i32, base: i32) -> (i32, f64) {
    (n % base, (n / base) as f64)
}

#[test]
fn integers_travel_on_integer_wires() {
    assert_eq!(
        CircuitCat.digits().graph().smt().unwrap(),
        "(declare-const i0 Int)
(declare-const i1 Int)
(define-fun n1 () Int (- i0 (* i1 (ite (= (< i0 0) (< i1 0)) (div (abs i0) (abs i1)) (- (div (abs i0) (abs i1)))))))
(define-fun n2 () Int (ite (= (< i0 0) (< i1 0)) (div (abs i0) (abs i1)) (- (div (abs i0) (abs i1)))))
(define-fun n3 () Real (to_real n2))
(define-fun o0 () Int n1)
(define-fun o1 () Real n3)
"
    );
}
