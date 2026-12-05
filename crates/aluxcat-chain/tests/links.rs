//! Converted functions as chains of primitives, denoting what they compose to.

#![allow(clippy::float_cmp)]

use aluxcat_category::{Denote as _, cat};
use aluxcat_chain::ChainCat;
use aluxcat_fn::FnCat;
use aluxcat_term::TermCat;

const CHAIN: ChainCat<FnCat> = ChainCat(FnCat);

#[cat]
fn magnitude(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

#[cat]
fn relu(x: f64) -> f64 {
    if x < 0.0 { 0.0 } else { x }
}

#[test]
fn a_chain_denotes_what_it_composes() {
    assert_eq!(CHAIN.denote(&CHAIN.magnitude(), (3.0, 4.0)), magnitude(3.0, 4.0));
    for x in [-1.0, 2.5] {
        assert_eq!(CHAIN.denote(&CHAIN.relu(), x), relu(x));
    }
}

#[test]
fn a_chain_ends_with_its_last_primitive() {
    let chain = CHAIN.magnitude();
    assert_eq!(chain.links().last().map(String::as_str), Some("sqrt"));
    assert_eq!(chain.links().first().map(String::as_str), Some("dup"));
    assert_eq!(chain.links().iter().filter(|link| link.ends_with("mul)") || *link == "mul").count(), 2);
}

#[test]
fn a_chain_over_terms_evaluates_to_the_term() {
    assert_eq!(ChainCat(TermCat).magnitude().into_eval(), TermCat.magnitude());
}
