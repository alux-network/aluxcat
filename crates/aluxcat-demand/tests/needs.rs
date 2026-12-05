//! What converted functions need of their arguments.

// The functions leave arguments unread on purpose, and answer exactly.
#![allow(unused_variables, clippy::float_cmp)]

use aluxcat_category::cat;
use aluxcat_demand::{Demand, DemandCat};

#[cat]
fn first_doubled(x: f64, y: f64) -> f64 {
    x + x
}

#[cat]
fn constant(x: f64) -> f64 {
    3.0
}

#[cat]
fn pick(c: bool, x: f64, y: f64) -> f64 {
    if c { x } else { y }
}

#[cat]
fn halves(x: f64, y: f64) -> (f64, f64) {
    (x * 2.0, y)
}

#[cat]
fn middle(xs: [f64; 3]) -> f64 {
    xs[1]
}

#[test]
fn an_unread_argument_is_not_needed() {
    let pair = |a, b| Demand::Pair(Box::new(a), Box::new(b));
    assert_eq!(DemandCat.first_doubled().needs(Demand::All), pair(Demand::All, Demand::Nothing));
    assert_eq!(DemandCat.constant().needs(Demand::All), Demand::Nothing);
    assert_eq!(first_doubled(1.0, 2.0) + constant(0.0), 5.0);
}

#[test]
fn a_choice_needs_its_condition_and_both_alternatives() {
    assert_eq!(DemandCat.pick().needs(Demand::All), Demand::All);
    assert_eq!(DemandCat.pick().needs(Demand::Nothing), Demand::Nothing);
    assert_eq!(pick(true, 1.0, 2.0), 1.0);
}

#[test]
fn half_an_output_needs_half_the_input() {
    let pair = |a, b| Demand::Pair(Box::new(a), Box::new(b));
    let right_only = pair(Demand::Nothing, Demand::All);
    assert_eq!(DemandCat.halves().needs(right_only.clone()), right_only);
    assert_eq!(DemandCat.halves().needs(pair(Demand::All, Demand::Nothing)), pair(Demand::All, Demand::Nothing));
    assert_eq!(halves(1.0, 2.0), (2.0, 2.0));
}

#[test]
fn an_index_needs_one_component() {
    let expected = Demand::Array(vec![Demand::Nothing, Demand::All, Demand::Nothing]);
    assert_eq!(DemandCat.middle().needs(Demand::All), expected);
    assert_eq!(middle([1.0, 2.0, 3.0]), 2.0);
}
