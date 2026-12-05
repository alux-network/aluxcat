//! Converted functions as circuits.

// Each function is converted to be drawn; its plain Rust form is not called here.
#![allow(dead_code)]

use aluxcat_category::{Fork as _, cat};
use aluxcat_circuit::{CircuitCat, Port};
use aluxcat_num::Num as _;
use aluxcat_traced::Feedback as _;

#[cat]
fn square_plus(x: f64, y: f64) -> f64 {
    x * x + y
}

#[cat]
fn twice_square(x: f64) -> f64 {
    x * x + x * x
}

#[cat]
fn clamp(x: f64, low: f64, high: f64) -> f64 {
    x.max(low).min(high)
}

#[cat]
fn scaled(x: f64) -> f64 {
    let a = 3.0 * x;
    a * a + 3.0
}

fn labels(graph: &aluxcat_circuit::Graph) -> Vec<&str> {
    graph.nodes().iter().map(|node| node.label.as_str()).collect()
}

#[test]
fn a_converted_function_is_wired_from_its_input_to_its_output() {
    let graph = CircuitCat.square_plus().graph();
    assert_eq!(labels(&graph), ["In", "×", "+", "Out"]);
    let x = Port { node: 0, output: 0 };
    let y = Port { node: 0, output: 1 };
    assert_eq!(graph.nodes()[1].inputs, [x, x], "x fans out to both inputs of ×");
    assert_eq!(graph.nodes()[2].inputs, [Port { node: 1, output: 0 }, y]);
}

#[test]
fn a_repeated_computation_is_one_component() {
    let graph = CircuitCat.twice_square().graph();
    assert_eq!(labels(&graph), ["In", "×", "+", "Out"]);
    let square = Port { node: 1, output: 0 };
    assert_eq!(graph.nodes()[2].inputs, [square, square]);
}

#[test]
fn a_constant_used_twice_is_one_component() {
    let graph = CircuitCat.scaled().graph();
    assert_eq!(labels(&graph), ["In", "3.0", "×", "×", "+", "Out"]);
}

#[test]
fn min_and_max_are_components() {
    let graph = CircuitCat.clamp().graph();
    assert_eq!(labels(&graph), ["In", "max", "min", "Out"]);
}

#[test]
fn a_circuit_renders_as_dot() {
    let dot = CircuitCat.square_plus().graph().dot().to_string();
    let expected = r#"digraph {
  rankdir=LR;
  node [shape=Mrecord];
  c0 [label="{In|{<o0>|<o1>}}"];
  c1 [label="{{<i0>|<i1>}|×|{<o0>}}"];
  c2 [label="{{<i0>|<i1>}|+|{<o0>}}"];
  c3 [label="{{<i0>}|Out}"];
  c0:o0 -> c1:i0;
  c0:o0 -> c1:i1;
  c1:o0 -> c2:i0;
  c0:o1 -> c2:i1;
  c2:o0 -> c3:i0;
}"#;
    assert_eq!(dot, expected);
}

#[cat]
#[derive(Clone, Copy, Debug, PartialEq, alux_shape::Shape)]
enum Reading {
    Missing,
    Celsius(f64),
    Fahrenheit(f64),
}

/// A reading travels on its alternatives' wires, as the coproduct it is taken to.
impl aluxcat_circuit::Wires for Reading {
    fn bus(node: usize, next: &mut usize) -> aluxcat_circuit::Bus {
        <alux_shape::Sum2<(), alux_shape::Sum2<f64, f64>>>::bus(node, next)
    }

    fn scalars(out: &mut Vec<aluxcat_circuit::Scalar>) {
        <alux_shape::Sum2<(), alux_shape::Sum2<f64, f64>>>::scalars(out);
    }
}

#[cat]
fn celsius(r: Reading, fallback: f64) -> f64 {
    match r {
        Reading::Fahrenheit(f) => (f - 32.0) * 5.0 / 9.0,
        Reading::Missing => fallback,
        Reading::Celsius(c) => c,
    }
}

#[test]
fn a_match_is_a_mux_per_output_wire() {
    let graph = CircuitCat.celsius().graph();
    let muxes = graph.nodes().iter().filter(|node| node.label == "mux").count();
    assert_eq!(labels(&graph).first(), Some(&"In"));
    assert_eq!(labels(&graph).last(), Some(&"Out"));
    assert!(labels(&graph).contains(&"÷"));
    // Two joins for three arms mux the one output wire, after the alphabetical reorder muxes tags.
    assert!(muxes >= 2, "{:?}", labels(&graph));
    assert!(!graph.nodes().iter().any(|node| node.outputs == 0 && node.inputs.is_empty()), "no empty component");
}

#[test]
fn feedback_is_a_register_wired_back() {
    let cat = CircuitCat;
    let running_sum = cat.feedback(0_i64, cat.fork(cat.add(), cat.add()));
    let graph = running_sum.graph();
    assert_eq!(labels(&graph), ["In", "state 0", "+", "Out"]);
    let sum = Port { node: 2, output: 0 };
    assert_eq!(graph.nodes()[1].inputs, [sum], "the state register holds the sum");
    assert_eq!(graph.nodes()[2].inputs, [Port { node: 0, output: 0 }, Port { node: 1, output: 0 }]);
}

#[cat]
fn smooth_step(x: f64) -> f64 {
    let poly = |t: f64| t * t * (3.0 - 2.0 * t);
    poly(poly(x))
}

#[test]
fn an_applied_closure_is_drawn_once_per_application() {
    let graph = CircuitCat.smooth_step().graph();
    let multiplies = graph.nodes().iter().filter(|node| node.label == "×").count();
    assert_eq!(multiplies, 6, "{:?}", labels(&graph));
}

#[cat]
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    let products: [f64; 3] = std::array::from_fn(|i| a[i] * b[i]);
    products.into_iter().sum()
}

#[test]
fn a_dot_product_is_three_multipliers_and_two_adders() {
    assert_eq!(labels(&CircuitCat.dot().graph()), ["In", "×", "×", "×", "+", "+", "Out"]);
}

/// A closure passed on as a value, not inlined.
#[cat]
fn passed_on(x: f64) -> f64 {
    let f = |y: f64| y * x;
    let g = f;
    g(2.0) + x
}

#[test]
fn a_closure_value_is_drawn_where_it_is_applied() {
    assert_eq!(labels(&CircuitCat.passed_on().graph()), ["In", "2.0", "×", "+", "Out"]);
}
