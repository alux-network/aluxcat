//! Converted functions written as GLSL, one statement per shared component.

// Each function is converted to be written as code; its plain Rust form is not called here.
#![allow(dead_code)]

use aluxcat_category::cat;
use aluxcat_circuit::CircuitCat;
use aluxcat_glsl::{GlslExt as _, Stateful};

#[cat]
fn magnitude(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

#[cat]
fn relu(x: f64) -> f64 {
    if x < 0.0 { 0.0 } else { x }
}

#[cat]
fn running_sum(x: i64, #[state(0)] total: i64) -> (i64, i64) {
    let sum = total + x;
    (sum, sum)
}

#[test]
fn a_function_is_one_statement_per_component() {
    assert_eq!(
        CircuitCat.magnitude().graph().glsl("magnitude").unwrap(),
        "void magnitude(in float i0, in float i1, out float o0) {
    float n1 = i0 * i0;
    float n2 = i1 * i1;
    float n3 = n1 + n2;
    float n4 = sqrt(n3);
    o0 = n4;
}
"
    );
}

#[test]
fn a_choice_is_a_conditional_on_a_truth() {
    let glsl = CircuitCat.relu().graph().glsl("relu").unwrap();
    assert!(glsl.contains("bool n2 = i0 < n1;"), "{glsl}");
    assert!(glsl.contains("? "), "{glsl}");
}

#[test]
fn a_register_has_no_glsl_function() {
    assert_eq!(CircuitCat.running_sum().graph().glsl("sum"), Err(Stateful("state 0".to_owned())));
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
        CircuitCat.digits().graph().glsl("digits").unwrap(),
        "void digits(in int i0, in int i1, out int o0, out float o1) {
    int n1 = i0 % i1;
    int n2 = i0 / i1;
    float n3 = float(n2);
    o0 = n1;
    o1 = n3;
}
"
    );
}
