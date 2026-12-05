//! Derivatives of converted functions, against the derivatives calculus states for them.

#![allow(clippy::float_cmp)]

use aluxcat_ad::{Ad, Dual};
use aluxcat_category::cat;
use aluxcat_fn::FnCat;

const AD: Ad<FnCat> = Ad(FnCat);

#[cat]
fn square_plus(x: f64, y: f64) -> f64 {
    x * x + y
}

#[cat]
fn magnitude(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

#[cat]
fn wave(x: f64) -> f64 {
    (x * x).sin()
}

#[cat]
fn horner(x: f64) -> f64 {
    let a = 2.0 * x + 1.0;
    let b = a * x - 3.0;
    b * x + 0.5
}

#[cat]
fn relu(x: f64) -> f64 {
    if x > 0.0 { x } else { 0.0 }
}

#[cat]
fn quotient(x: f64, y: f64) -> f64 {
    x / y + (x * y).exp() - x.ln()
}

fn close(got: f64, want: f64) {
    assert!((got - want).abs() < 1e-9, "got {got}, want {want}");
}

#[test]
fn a_polynomial_of_two_variables() {
    let d = AD.square_plus().derivative((3.0, 1.0));
    assert_eq!((d.call((1.0, 0.0)), d.call((0.0, 1.0))), (6.0, 1.0));
}

#[test]
fn the_gradient_of_the_magnitude_is_the_unit_vector() {
    let ((x, y), r) = ((3.0, 4.0), 5.0);
    let (value, d) = AD.magnitude().at((x, y));
    assert_eq!(value, r);
    close(d.call((1.0, 0.0)), x / r);
    close(d.call((0.0, 1.0)), y / r);
}

#[test]
fn the_chain_rule_through_sin() {
    for x in [-1.5, 0.0, 0.3, 2.0] {
        close(AD.wave().derivative(x).call(1.0), 2.0 * x * (x * x).cos());
    }
}

#[test]
fn let_bindings_differentiate_as_their_expansion() {
    // 2x³ + x² - 3x + 0.5, whose derivative is 6x² + 2x - 3.
    for x in [-2.0, 0.0, 1.0, 3.5] {
        close(AD.horner().derivative(x).call(1.0), 6.0 * x * x + 2.0 * x - 3.0);
    }
}

#[test]
fn a_choice_differentiates_the_branch_it_takes() {
    assert_eq!(AD.relu().derivative(2.0).call(1.0), 1.0);
    assert_eq!(AD.relu().derivative(-2.0).call(1.0), 0.0);
}

#[test]
fn division_exp_and_log() {
    let (x, y) = (1.5, 0.5);
    let d = AD.quotient().derivative((x, y));
    close(d.call((1.0, 0.0)), 1.0 / y + y * (x * y).exp() - 1.0 / x);
    close(d.call((0.0, 1.0)), -x / (y * y) + x * (x * y).exp());
}

#[test]
fn values_are_the_functions_differentiated() {
    for x in [0.5, 1.0, 2.5] {
        assert_eq!(AD.square_plus().at((x, 2.0)).0, square_plus(x, 2.0));
        assert_eq!(AD.magnitude().at((x, 2.0)).0, magnitude(x, 2.0));
        assert_eq!(AD.wave().at(x).0, wave(x));
        assert_eq!(AD.horner().at(x).0, horner(x));
        assert_eq!(AD.relu().at(x).0, relu(x));
        assert_eq!(AD.quotient().at((x, 2.0)).0, quotient(x, 2.0));
    }
}

const RAD: Ad<Dual<FnCat>> = Ad(Dual(FnCat));

#[test]
fn reverse_mode_answers_the_whole_gradient_at_once() {
    let ((x, y), r) = ((3.0, 4.0), 5.0);
    let (gx, gy) = RAD.magnitude().derivative((x, y)).call(1.0);
    close(gx, x / r);
    close(gy, y / r);

    let (gx, gy) = RAD.quotient().derivative((1.5, 0.5)).call(1.0);
    let forward = AD.quotient().derivative((1.5, 0.5));
    close(gx, forward.call((1.0, 0.0)));
    close(gy, forward.call((0.0, 1.0)));
}

#[test]
fn reverse_mode_through_let_and_choice() {
    for x in [-2.0, 0.0, 1.0, 3.5] {
        close(RAD.horner().derivative(x).call(1.0), 6.0 * x * x + 2.0 * x - 3.0);
    }
    assert_eq!(RAD.relu().derivative(2.0).call(1.0), 1.0);
    assert_eq!(RAD.relu().derivative(-2.0).call(1.0), 0.0);
}

#[cat]
#[derive(Clone, Copy, Debug, Default, PartialEq, alux_shape::Shape)]
struct Point {
    x: f64,
    y: f64,
}

impl aluxcat_fn::Additive for Point {
    fn zero() -> Self {
        Point::default()
    }

    fn is_zero(&self) -> bool {
        *self == Point::default()
    }

    fn plus(self, other: Self) -> Self {
        Point { x: self.x + other.x, y: self.y + other.y }
    }
}

#[cat]
fn distance_squared(p: Point, q: Point) -> f64 {
    let dx = p.x - q.x;
    let dy = p.y - q.y;
    dx * dx + dy * dy
}

#[test]
fn a_gradient_comes_back_as_the_struct() {
    let (p, q) = (Point { x: 1.0, y: 2.0 }, Point { x: 4.0, y: -2.0 });
    let (gp, gq) = RAD.distance_squared().derivative((p, q)).call(1.0);
    assert_eq!(gp, Point { x: -6.0, y: 8.0 });
    assert_eq!(gq, Point { x: 6.0, y: -8.0 });
    assert_eq!(AD.distance_squared().at((p, q)).0, distance_squared(p, q));
    let forward = AD.distance_squared().derivative((p, q));
    assert_eq!(forward.call((Point { x: 1.0, y: 0.0 }, Point::default())), -6.0);
}

#[cat]
#[derive(Clone, Copy, Debug, Default, PartialEq, alux_shape::Shape)]
enum Mode {
    Scaled(f64),
    #[default]
    Square,
}

/// A mode's change is a change of its payload: changes of one variant add up, and a variant with no
/// payload changes by nothing.
impl aluxcat_fn::Additive for Mode {
    fn zero() -> Self {
        Mode::Square
    }

    fn is_zero(&self) -> bool {
        matches!(self, Mode::Square | Mode::Scaled(0.0))
    }

    fn plus(self, other: Self) -> Self {
        match (self, other) {
            (Mode::Scaled(a), Mode::Scaled(b)) => Mode::Scaled(a + b),
            (Mode::Square, change) | (change, Mode::Square) => change,
        }
    }
}

#[cat]
fn shaped(mode: Mode, x: f64) -> f64 {
    match mode {
        Mode::Square => x * x,
        Mode::Scaled(k) => k * x,
    }
}

#[test]
fn a_match_differentiates_the_arm_it_takes() {
    let x = 3.0;
    assert_eq!(AD.shaped().at((Mode::Square, x)).0, shaped(Mode::Square, x));
    assert_eq!(AD.shaped().derivative((Mode::Square, x)).call((Mode::Square, 1.0)), 2.0 * x);
    assert_eq!(AD.shaped().derivative((Mode::Scaled(5.0), x)).call((Mode::Scaled(0.0), 1.0)), 5.0);

    let (by_mode, by_x) = RAD.shaped().derivative((Mode::Scaled(5.0), x)).call(1.0);
    assert_eq!((by_mode, by_x), (Mode::Scaled(x), 5.0));
    let (_, by_x) = RAD.shaped().derivative((Mode::Square, x)).call(1.0);
    assert_eq!(by_x, 2.0 * x);
}

#[cat]
fn smooth_step(x: f64) -> f64 {
    let poly = |t: f64| t * t * (3.0 - 2.0 * t);
    poly(poly(x))
}

#[test]
fn a_closure_differentiates_through_its_inlined_body() {
    // d/dx p(p(x)) = p'(p(x)) · p'(x), with p(t) = 3t² - 2t³ and p'(t) = 6t - 6t².
    let p = |t: f64| t * t * (3.0 - 2.0 * t);
    let dp = |t: f64| 6.0 * t - 6.0 * t * t;
    for x in [0.1, 0.5, 0.8] {
        close(AD.smooth_step().derivative(x).call(1.0), dp(p(x)) * dp(x));
        close(RAD.smooth_step().derivative(x).call(1.0), dp(p(x)) * dp(x));
        assert_eq!(AD.smooth_step().at(x).0, smooth_step(x));
    }
}

#[cat]
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    let products: [f64; 3] = std::array::from_fn(|i| a[i] * b[i]);
    products.into_iter().sum()
}

#[test]
fn the_gradient_of_a_dot_product_is_the_other_array() {
    let (a, b) = ([1.0, -2.0, 0.5], [4.0, 0.25, -3.0]);
    assert_eq!(AD.dot().at((a, b)).0, dot(a, b));
    assert_eq!(RAD.dot().derivative((a, b)).call(1.0), (b, a));
    assert_eq!(AD.dot().derivative((a, b)).call(([1.0, 0.0, 0.0], [0.0; 3])), b[0]);
}

/// A closure passed on as a value, not inlined.
#[cat]
fn passed_on(x: f64, y: f64) -> f64 {
    let f = |z: f64| z * x + y * y;
    let g = f;
    g(x) * y
}

#[test]
fn a_closure_value_differentiates_forward() {
    // (x² + y²) y: d/dx = 2xy, d/dy = x² + 3y².
    for (x, y) in [(0.5, 2.0), (-1.0, 0.25), (3.0, -1.5)] {
        assert_eq!(AD.passed_on().at((x, y)).0, passed_on(x, y));
        close(AD.passed_on().derivative((x, y)).call((1.0, 0.0)), 2.0 * x * y);
        close(AD.passed_on().derivative((x, y)).call((0.0, 1.0)), x * x + 3.0 * y * y);
    }
}

// `as` is the conversion the macro reads.
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
#[cat]
fn bucket(x: f64, width: i64) -> f64 {
    let index = x as i64 / width;
    x + (index % 4) as f64
}

#[test]
fn integer_steps_are_flat() {
    for x in [-7.5, 0.25, 3.0, 13.75] {
        assert_eq!(AD.bucket().derivative((x, 3)).call((1.0, 0)), 1.0);
    }
    assert_eq!(bucket(10.0, 3), 13.0);
}

#[test]
fn a_closure_value_differentiates_in_reverse() {
    // (x² + y²) y: ∇ = (2xy, x² + 3y²).
    for (x, y) in [(0.5, 2.0), (-1.0, 0.25), (3.0, -1.5)] {
        assert_eq!(RAD.passed_on().at((x, y)).0, passed_on(x, y));
        let (dx, dy) = RAD.passed_on().derivative((x, y)).call(1.0);
        close(dx, 2.0 * x * y);
        close(dy, x * x + 3.0 * y * y);
    }
}
