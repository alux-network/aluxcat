//! Gradient descent on converted functions, to the points calculus finds.

use aluxcat_ad::{Ad, DescentExt as _, Dual};
use aluxcat_category::cat;
use aluxcat_fn::FnCat;

const RAD: Ad<Dual<FnCat>> = Ad(Dual(FnCat));

#[cat]
fn bowl(x: f64, y: f64) -> f64 {
    (x - 3.0) * (x - 3.0) + 2.0 * (y + 1.0) * (y + 1.0)
}

#[cat]
fn hill(x: f64) -> f64 {
    4.0 - (x - 1.0) * (x - 1.0)
}

#[test]
fn descent_reaches_the_bottom_of_a_bowl() {
    let (at, steps) = RAD.bowl().minimize_n(0.1, (0.0, 0.0), 10_000);
    assert!((at.0 - 3.0).abs() < 1e-9 && (at.1 + 1.0).abs() < 1e-9, "stopped at {at:?}");
    assert!(steps < 10_000, "a fixed point, not the step limit");
    assert!(bowl(at.0, at.1) < 1e-12);
}

#[test]
fn ascent_reaches_the_top_of_a_hill() {
    let top = RAD.hill().maximize(0.25, -5.0, 10_000);
    assert!((top - 1.0).abs() < 1e-9, "stopped at {top}");
    assert!((hill(top) - 4.0).abs() < 1e-12);
}

#[test]
fn the_trace_starts_where_asked_and_goes_down() {
    let trace = RAD.bowl().minimize_l(0.1, (0.0, 0.0), 20);
    assert_eq!(trace.len(), 21);
    assert_eq!(trace[0], (0.0, 0.0));
    assert!(trace.windows(2).all(|w| bowl(w[1].0, w[1].1) <= bowl(w[0].0, w[0].1)));
}
