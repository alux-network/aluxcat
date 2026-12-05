//! Gold tests after concat's `BasicTests`: each function's term and circuit, pinned in
//! `tests/gold/<name>.txt`, and its morphism run against the plain function. `UPDATE_GOLD=1`
//! rewrites the files.

// The functions mirror concat's tests, not idiomatic Rust, and answer exactly.
#![allow(clippy::float_cmp, clippy::nonminimal_bool, clippy::cast_lossless)]

use aluxcat_category::{Denote as _, cat};
use aluxcat_circuit::CircuitCat;
use aluxcat_fn::FnCat;
use aluxcat_term::TermCat;
use std::path::PathBuf;

/// Compares `actual` with the gold file `name`, or writes it under `UPDATE_GOLD`.
fn gold(name: &str, actual: &str) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/gold").join(format!("{name}.txt"));
    if std::env::var_os("UPDATE_GOLD").is_some() {
        std::fs::write(&path, actual).expect("the gold file is written");
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("no gold file {}", path.display()));
    assert_eq!(actual, expected, "{name} differs from its gold file");
}

/// States a gold test: the term and circuit of `$f`, and its morphism at `$input` against the plain function.
macro_rules! gold {
    ($test:ident, $f:ident, $input:expr, $($arg:expr),+) => {
        #[test]
        fn $test() {
            let text = format!("{}\n\n{}\n", TermCat.$f(), CircuitCat.$f().graph().dot());
            gold(stringify!($f), &text);
            assert_eq!(FnCat.denote(&FnCat.$f(), $input), $f($($arg),+));
        }
    };
}

#[cat]
fn add(x: f64, y: f64) -> f64 {
    x + y
}

#[cat]
fn dup(x: f64) -> (f64, f64) {
    (x, x)
}

#[cat]
fn fst(p: (f64, f64)) -> f64 {
    p.0
}

#[cat]
fn twice(x: f64) -> f64 {
    x + x
}

#[cat]
fn sqr(x: f64) -> f64 {
    x * x
}

#[cat]
fn complex_mul(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

#[cat]
fn mag_sqr(x: f64, y: f64) -> f64 {
    x * x + y * y
}

#[cat]
fn cos_sin_prod(x: f64, y: f64) -> (f64, f64) {
    let z = x * y;
    (z.cos(), z.sin())
}

#[cat]
fn xp3y(x: f64, y: f64) -> f64 {
    x + 3.0 * y
}

#[cat]
fn horner(x: f64) -> f64 {
    1.0 + x * (3.0 + x * 5.0)
}

#[cat]
fn cos_2xx(x: f64) -> f64 {
    (2.0 * x * x).cos()
}

#[cat]
fn log_2xx(x: f64) -> f64 {
    (2.0 * x * x).ln()
}

#[cat]
fn times_13(x: i64) -> bool {
    13 * x == 130
}

#[cat]
fn mul_int(x: i64, y: i64) -> i64 {
    x * y
}

#[cat]
fn quot_int(x: i64, y: i64) -> i64 {
    x / y
}

#[cat]
fn not_equal_3(x: i64) -> bool {
    !(x == 3)
}

#[cat]
fn unequal_3(x: i64) -> bool {
    x != 3
}

#[cat]
fn equal_3(x: i64) -> bool {
    x == 3
}

#[cat]
fn subtract_1(x: f64) -> f64 {
    x - 1.0
}

#[cat]
fn random_math(x: f64, y: f64) -> f64 {
    let d = 4.0 - (y + x * 3.0);
    d * d
}

#[cat]
fn plus_mul_integer(x: i64, y: i64) -> i64 {
    x * (x + y)
}

#[cat]
fn ge_integer_b(x: i64, y: i64) -> bool {
    !(x < y)
}

#[cat]
fn sum_pair(xs: [i64; 2]) -> i64 {
    xs[0] + xs[1]
}

#[cat]
fn sum_a(xs: [f64; 5]) -> f64 {
    xs[0] + xs[1] + xs[2] + xs[3] + xs[4]
}

#[cat]
fn fmap_not(bs: [bool; 2]) -> [bool; 2] {
    std::array::from_fn(|i| !bs[i])
}

#[cat]
fn max_of(x: f64, y: f64) -> f64 {
    if x > y { x } else { y }
}

#[cat]
fn as_float(n: i32) -> f64 {
    n as f64 / 2.0
}

gold!(gold_add, add, (1.5, 2.0), 1.5, 2.0);
gold!(gold_dup, dup, 3.0, 3.0);
gold!(gold_fst, fst, (1.0, 2.0), (1.0, 2.0));
gold!(gold_twice, twice, 2.5, 2.5);
gold!(gold_sqr, sqr, -3.0, -3.0);
gold!(gold_complex_mul, complex_mul, ((1.0, 2.0), (3.0, -1.0)), (1.0, 2.0), (3.0, -1.0));
gold!(gold_mag_sqr, mag_sqr, (3.0, 4.0), 3.0, 4.0);
gold!(gold_cos_sin_prod, cos_sin_prod, (0.5, 2.0), 0.5, 2.0);
gold!(gold_xp3y, xp3y, (1.0, 2.0), 1.0, 2.0);
gold!(gold_horner, horner, 2.0, 2.0);
gold!(gold_cos_2xx, cos_2xx, 0.75, 0.75);
gold!(gold_log_2xx, log_2xx, 0.75, 0.75);
gold!(gold_times_13, times_13, 10, 10);
gold!(gold_mul_int, mul_int, (6, -7), 6, -7);
gold!(gold_quot_int, quot_int, (-7, 2), -7, 2);
gold!(gold_not_equal_3, not_equal_3, 3, 3);
gold!(gold_unequal_3, unequal_3, 4, 4);
gold!(gold_equal_3, equal_3, 3, 3);
gold!(gold_subtract_1, subtract_1, 0.5, 0.5);
gold!(gold_random_math, random_math, (1.0, -2.0), 1.0, -2.0);
gold!(gold_plus_mul_integer, plus_mul_integer, (3, 4), 3, 4);
gold!(gold_ge_integer_b, ge_integer_b, (3, 4), 3, 4);
gold!(gold_sum_pair, sum_pair, [3, 4], [3, 4]);
gold!(gold_sum_a, sum_a, [1.0, 2.0, 3.0, 4.0, 5.0], [1.0, 2.0, 3.0, 4.0, 5.0]);
gold!(gold_fmap_not, fmap_not, [true, false], [true, false]);
gold!(gold_max_of, max_of, (1.0, 2.0), 1.0, 2.0);
gold!(gold_as_float, as_float, 7, 7);
