//! A derivative as its matrix and its circuit at once, concat's `LC`.

use aluxcat_ad::Ad;
use aluxcat_both::{Both, BothCat};
use aluxcat_category::cat;
use aluxcat_circuit::CircuitCat;
use aluxcat_matrix::MatrixCat;

#[cat]
fn magnitude(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

#[test]
fn a_derivative_is_its_jacobian_and_its_circuit() {
    let Both(jacobian, circuit) = Ad(BothCat(MatrixCat, CircuitCat)).magnitude().derivative((3.0, 4.0));
    let rows = jacobian.rows();
    assert!((rows[0][0] - 0.6).abs() < 1e-12 && (rows[0][1] - 0.8).abs() < 1e-12, "{rows:?}");
    let graph = circuit.graph();
    let labels: Vec<&str> = graph.nodes().iter().map(|node| node.label.as_str()).collect();
    assert!(labels.contains(&"+"), "{labels:?}");
    assert!(labels.contains(&"×"), "{labels:?}");
    assert!(magnitude(3.0, 4.0) > 0.0);
}
