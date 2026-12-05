//! Integer division, remainder, rounding, and `as`, converted and run against the functions they were converted
//! from.

#![allow(clippy::float_cmp, clippy::cast_possible_truncation, clippy::cast_precision_loss)]

use aluxcat_category::{Denote as _, cat};
use aluxcat_fn::FnCat;
use aluxcat_term::TermCat;

#[cat]
fn digits(n: i64) -> (i64, i64) {
    (n / 10, n % 10)
}

#[cat]
fn mean(total: i64, count: i64) -> f64 {
    total as f64 / count as f64
}

#[cat]
fn bucket(x: f64, width: f64) -> i64 {
    (x / width).floor() as i64
}

#[cat]
fn rounded(x: f64) -> (f64, f64) {
    (x.ceil(), x.trunc())
}

#[test]
fn integer_division_truncates_toward_zero() {
    for n in [-123, -7, 0, 9, 4567] {
        assert_eq!(FnCat.denote(&FnCat.digits(), n), digits(n));
    }
}

#[test]
fn conversions_and_rounding_agree() {
    for (t, c) in [(7, 2), (-9, 4), (0, 3)] {
        assert_eq!(FnCat.denote(&FnCat.mean(), (t, c)), mean(t, c));
    }
    for x in [-2.5, -0.1, 0.0, 3.7, 12.0] {
        assert_eq!(FnCat.denote(&FnCat.bucket(), (x, 0.5)), bucket(x, 0.5));
        assert_eq!(FnCat.denote(&FnCat.rounded(), x), rounded(x));
    }
}

#[test]
fn the_terms_name_the_integer_primitives() {
    assert_eq!(TermCat.digits().to_string(), "quot ∘ (id △ const 10) △ rem ∘ (id △ const 10)");
    assert_eq!(TermCat.bucket().to_string(), "convert ∘ floor ∘ divide");
}
