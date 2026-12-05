//! Each converted function means, in the category of Rust functions, exactly the function it was
//! converted from.

// The converted functions are written to exercise each conversion, not as idiomatic Rust, and the
// morphism must agree with the function exactly, floats included.
#![allow(clippy::comparison_chain, clippy::bool_to_int_with_if, clippy::nonminimal_bool, clippy::float_cmp)]

use aluxcat_category::{Denote as _, cat};
use aluxcat_fn::FnCat;
use aluxcat_term::TermCat;

#[cat]
fn square_plus(x: f64, y: f64) -> f64 {
    x * x + y
}

#[cat]
fn affine(x: i64) -> i64 {
    3 * x - 7
}

#[cat]
fn clamp(x: f64, low: f64, high: f64) -> f64 {
    x.max(low).min(high)
}

#[cat]
fn sign(x: i64) -> i64 {
    if x < 0 {
        -1
    } else if x == 0 {
        0
    } else {
        1
    }
}

#[cat]
fn between(x: i64, low: i64, high: i64) -> bool {
    low <= x && x <= high && !(x == 13)
}

#[cat]
fn horner(x: f64) -> f64 {
    let a = 2.0 * x + 1.0;
    let b = a * x - 3.0;
    b * x + 0.5
}

#[cat]
fn swap_sum(p: (i64, i64)) -> (i64, i64) {
    (p.1, p.0 + p.1)
}

#[cat]
fn twice_applied(x: i64) -> i64 {
    let add_x = |y: i64| y + x;
    add_x(add_x(10))
}

#[cat]
fn magnitude(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

const FLOATS: [f64; 6] = [-3.5, -1.0, 0.0, 0.25, 2.0, 10.0];
const INTS: [i64; 7] = [-20, -1, 0, 1, 7, 13, 40];

#[test]
fn square_plus_agrees() {
    let morph = FnCat.square_plus();
    for x in FLOATS {
        for y in FLOATS {
            assert_eq!(FnCat.denote(&morph, (x, y)), square_plus(x, y));
        }
    }
}

#[test]
fn affine_agrees() {
    let morph = FnCat.affine();
    for x in INTS {
        assert_eq!(FnCat.denote(&morph, x), affine(x));
    }
}

#[test]
fn clamp_agrees() {
    let morph = FnCat.clamp();
    for x in FLOATS {
        assert_eq!(FnCat.denote(&morph, (x, (-1.0, 2.0))), clamp(x, -1.0, 2.0));
    }
}

#[test]
fn sign_agrees() {
    let morph = FnCat.sign();
    for x in INTS {
        assert_eq!(FnCat.denote(&morph, x), sign(x));
    }
}

#[test]
fn between_agrees() {
    let morph = FnCat.between();
    for x in INTS {
        assert_eq!(FnCat.denote(&morph, (x, (-1, 20))), between(x, -1, 20));
    }
}

#[test]
fn horner_agrees() {
    let morph = FnCat.horner();
    for x in FLOATS {
        assert_eq!(FnCat.denote(&morph, x), horner(x));
    }
}

#[test]
fn swap_sum_agrees() {
    let morph = FnCat.swap_sum();
    for a in INTS {
        for b in INTS {
            assert_eq!(FnCat.denote(&morph, (a, b)), swap_sum((a, b)));
        }
    }
}

#[test]
fn closures_agree() {
    let morph = FnCat.twice_applied();
    for x in INTS {
        assert_eq!(FnCat.denote(&morph, x), twice_applied(x));
    }
}

#[test]
fn magnitude_agrees() {
    let morph = FnCat.magnitude();
    for x in FLOATS {
        for y in FLOATS {
            assert_eq!(FnCat.denote(&morph, (x, y)), magnitude(x, y));
        }
    }
}

#[test]
fn a_converted_function_is_written_as_its_term() {
    assert_eq!(TermCat.square_plus().to_string(), "add ∘ (mul ∘ (exl △ exl) △ exr)");
    assert_eq!(TermCat.affine().to_string(), "sub ∘ (mul ∘ (const 3 △ id) △ const 7)");
}

#[cat]
fn cube<T>(x: T) -> T
where
    T: core::ops::Mul<Output = T> + Copy,
{
    x * x * x
}

#[test]
fn a_generic_function_converts_at_every_type() {
    for x in INTS {
        assert_eq!(FnCat.denote(&FnCat.cube::<i64>(), x), cube(x));
    }
    for x in FLOATS {
        assert_eq!(FnCat.denote(&FnCat.cube::<f64>(), x), cube(x));
    }
    assert_eq!(TermCat.cube::<u8>().to_string(), "mul ∘ (mul ∘ (id △ id) △ id)");
}

#[cat]
fn sq(x: f64) -> f64 {
    x * x
}

#[cat]
fn norm2(x: f64, y: f64) -> f64 {
    sq(x) + sq(y)
}

#[cat]
fn hypot(x: f64, y: f64) -> f64 {
    norm2(x, y).sqrt()
}

mod geometry {
    use aluxcat_category::cat;

    #[cat]
    pub fn dot(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
        ax * bx + ay * by
    }
}

#[cat]
fn self_dot(x: f64, y: f64) -> f64 {
    geometry::dot(x, y, x, y) - cube::<f64>(x) + 1.0
}

#[test]
fn calls_of_converted_functions_agree() {
    for x in FLOATS {
        for y in FLOATS {
            assert_eq!(FnCat.denote(&FnCat.norm2(), (x, y)), norm2(x, y));
            assert_eq!(FnCat.denote(&FnCat.hypot(), (x, y)), hypot(x, y));
            assert_eq!(FnCat.denote(&FnCat.self_dot(), (x, y)), self_dot(x, y));
        }
    }
}

#[test]
fn a_call_is_its_callee_after_the_fork_of_its_arguments() {
    assert_eq!(TermCat.norm2().to_string(), "add ∘ (mul ∘ (id △ id) ∘ exl △ mul ∘ (id △ id) ∘ exr)");
    assert_eq!(TermCat.hypot().to_string(), "sqrt ∘ add ∘ (mul ∘ (id △ id) ∘ exl △ mul ∘ (id △ id) ∘ exr)");
}

#[cat]
#[derive(Clone, Copy, Debug, PartialEq, alux_shape::Shape)]
struct Vec3 {
    x: f64,
    y: f64,
    z: f64,
}

#[cat]
fn length_squared(v: Vec3) -> f64 {
    v.x * v.x + v.y * v.y + v.z * v.z
}

#[cat]
fn scaled(v: Vec3, k: f64) -> Vec3 {
    Vec3 { z: v.z * k, x: v.x * k, y: v.y * k }
}

#[cat]
fn rescaled_length(v: Vec3) -> f64 {
    let w: Vec3 = scaled(v, 2.0_f64);
    length_squared(w)
}

#[test]
fn structs_are_read_and_made_through_their_fields() {
    let v = Vec3 { x: 1.0, y: -2.0, z: 0.5 };
    assert_eq!(FnCat.denote(&FnCat.length_squared(), v), length_squared(v));
    assert_eq!(FnCat.denote(&FnCat.scaled(), (v, 3.0)), scaled(v, 3.0));
    assert_eq!(FnCat.denote(&FnCat.rescaled_length(), v), rescaled_length(v));
    assert_eq!(TermCat.vec3_y().to_string(), "exl ∘ exr ∘ repr");
}

#[cat]
#[derive(Clone, Copy, Debug, PartialEq, alux_shape::Shape)]
enum Reading {
    Missing,
    Celsius(f64),
    Fahrenheit(f64),
}

#[cat]
fn celsius(r: Reading, fallback: f64) -> f64 {
    match r {
        Reading::Fahrenheit(f) => (f - 32.0) * 5.0 / 9.0,
        Reading::Missing => fallback,
        Reading::Celsius(c) => c,
    }
}

#[cat]
fn warmer(r: Reading) -> Reading {
    match r {
        Reading::Celsius(c) => Reading::Celsius(c + 1.0),
        Reading::Fahrenheit(f) => Reading::Fahrenheit(f + 1.8),
        Reading::Missing => Reading::Missing,
    }
}

#[test]
fn enums_are_made_and_matched_through_their_alternatives() {
    for r in [Reading::Missing, Reading::Celsius(21.5), Reading::Fahrenheit(212.0)] {
        assert_eq!(FnCat.denote(&FnCat.celsius(), (r, -273.15)), celsius(r, -273.15));
        assert_eq!(FnCat.denote(&FnCat.warmer(), r), warmer(r));
    }
}

#[test]
fn a_match_is_a_join_after_distl() {
    assert_eq!(
        TermCat.celsius().to_string(),
        "(exr ▽ (divide ∘ (mul ∘ (sub ∘ (exr △ const 32.0) △ const 5.0) △ const 9.0) ▽ exr ∘ exl) ∘ distl) ∘ distl ∘ (id △ (inr ∘ inr ▽ inl ▽ inr ∘ inl) ∘ repr ∘ exl)"
    );
}

#[cat]
fn negated(x: f64) -> f64 {
    -x
}

/// Terms with no identity morphism, to show a converted function requires only what its term keeps.
struct NoIdentity;

impl aluxcat_category::Category for NoIdentity {
    type Hom<A, B> = aluxcat_term::Typed<A, B>;
}

impl aluxcat_category::Cartesian for NoIdentity {
    type Prod<A, B> = (A, B);
}

impl aluxcat_num::Num<f64> for NoIdentity {
    fn negate(&self) -> aluxcat_term::Typed<f64, f64> {
        aluxcat_num::Num::<f64>::negate(&TermCat)
    }

    fn add(&self) -> aluxcat_term::Typed<(f64, f64), f64> {
        aluxcat_num::Num::<f64>::add(&TermCat)
    }

    fn sub(&self) -> aluxcat_term::Typed<(f64, f64), f64> {
        aluxcat_num::Num::<f64>::sub(&TermCat)
    }

    fn mul(&self) -> aluxcat_term::Typed<(f64, f64), f64> {
        aluxcat_num::Num::<f64>::mul(&TermCat)
    }
}

#[test]
fn an_identity_the_term_drops_is_not_required() {
    assert_eq!(NoIdentity.negated().to_string(), "negate");
    assert_eq!(FnCat.denote(&FnCat.negated(), 2.5), negated(2.5));
}

#[cat]
fn shadowed(x: i64) -> i64 {
    let k = 3_i64;
    let scale = |y: i64| y * k;
    let k = 100_i64;
    scale(x) + k
}

#[test]
fn an_applied_closure_is_inlined() {
    let term = TermCat.twice_applied().to_string();
    assert!(!term.contains("curry") && !term.contains("apply"), "{term}");
    for x in INTS {
        assert_eq!(FnCat.denote(&FnCat.shadowed(), x), shadowed(x), "the closure reads the `k` it was defined beside");
    }
}

#[cat]
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    let products: [f64; 3] = std::array::from_fn(|i| a[i] * b[i]);
    products.into_iter().sum()
}

#[cat]
fn scaled_all(v: [f64; 3], k: f64) -> [f64; 3] {
    v.map(|x| x * k)
}

#[cat]
fn rotate(p: [f64; 2], c: f64, s: f64) -> [f64; 2] {
    [c * p[0] - s * p[1], s * p[0] + c * p[1]]
}

#[test]
fn arrays_unroll_into_projections_and_tabulations() {
    let (a, b) = ([1.0, -2.0, 0.5], [4.0, 0.25, -3.0]);
    assert_eq!(FnCat.denote(&FnCat.dot(), (a, b)), dot(a, b));
    assert_eq!(FnCat.denote(&FnCat.scaled_all(), (a, 3.0)), scaled_all(a, 3.0));
    assert_eq!(FnCat.denote(&FnCat.rotate(), ([1.0, 2.0], (0.6, 0.8))), rotate([1.0, 2.0], 0.6, 0.8));
    assert_eq!(
        TermCat.scaled_all().to_string(),
        "[mul ∘ (exr △ exr ∘ exl) ∘ (id △ at 0 ∘ exl), mul ∘ (exr △ exr ∘ exl) ∘ (id △ at 1 ∘ exl), mul ∘ (exr △ exr ∘ exl) ∘ (id △ at 2 ∘ exl)]"
    );
}

/// A closure passed on as a value, not inlined.
#[cat]
fn passed_on(x: f64) -> f64 {
    let f = |y: f64| y * x;
    let g = f;
    g(2.0) + x
}

#[test]
fn a_closure_passed_on_is_curried_and_applied() {
    let term = TermCat.passed_on().to_string();
    assert!(term.contains("curry") && term.contains("apply"), "{term}");
    for x in FLOATS {
        assert_eq!(FnCat.denote(&FnCat.passed_on(), x), passed_on(x));
    }
}

/// A pair whose second component is a pair: `.1` is that pair, not the middle of a triple.
#[cat]
fn nested_second(p: (f64, (f64, f64))) -> f64 {
    let inner: (f64, f64) = p.1;
    inner.0 * inner.1 + p.0
}

/// A triple: `.1` is its middle component.
#[cat]
fn triple_middle(t: (f64, f64, f64)) -> f64 {
    t.1 - t.2 * t.0
}

#[test]
fn a_component_of_a_nested_pair_is_not_a_component_of_a_triple() {
    assert_eq!(FnCat.denote(&FnCat.nested_second(), (1.0, (2.0, 3.0))), nested_second((1.0, (2.0, 3.0))));
    assert_eq!(FnCat.denote(&FnCat.triple_middle(), (1.0, (2.0, 3.0))), triple_middle((1.0, 2.0, 3.0)));
}
