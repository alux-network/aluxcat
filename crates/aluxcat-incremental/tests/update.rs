//! A converted function's value, changed by the change it propagates, is its value at the changed
//! input.

use aluxcat_category::cat;
use aluxcat_incremental::{Change, IncCat};

#[cat]
fn cubic(x: i64, y: i64) -> i64 {
    let s = x * x - 3 * y;
    s * x + y * y * y
}

#[cat]
fn piecewise(x: i64, y: i64) -> i64 {
    if x < y { x * y } else { (x - y).max(7) }
}

#[cat]
fn agreeing(x: i64, y: i64) -> bool {
    (x * x == y) ^ (x > 0)
}

#[cat]
fn wave(x: f64, y: f64) -> f64 {
    (x * y).sin() + y.exp() / (x * x + 1.0)
}

const INTS: [i64; 6] = [-5, -1, 0, 2, 3, 9];

#[test]
fn polynomial_changes_are_exact() {
    for (x, y) in INTS.iter().flat_map(|&x| INTS.map(|y| (x, y))) {
        for (dx, dy) in INTS.iter().flat_map(|&dx| INTS.map(|dy| (dx, dy))) {
            assert_eq!(IncCat.cubic().update((x, y), (dx, dy)), cubic(x + dx, y + dy), "at {x}, {y} by {dx}, {dy}");
        }
    }
}

#[test]
fn a_branch_switch_is_a_change_too() {
    for (x, y) in INTS.iter().flat_map(|&x| INTS.map(|y| (x, y))) {
        for (dx, dy) in INTS.iter().flat_map(|&dx| INTS.map(|dy| (dx, dy))) {
            assert_eq!(IncCat.piecewise().update((x, y), (dx, dy)), piecewise(x + dx, y + dy));
            assert_eq!(IncCat.agreeing().update((x, y), (dx, dy)), agreeing(x + dx, y + dy));
        }
    }
}

#[test]
fn float_changes_agree_up_to_rounding() {
    let floats = [-1.5, 0.0, 0.25, 2.0];
    for x in floats {
        for y in floats {
            for (dx, dy) in [(0.1, 0.0), (0.0, -0.3), (1.0, 1.0)] {
                let (got, want) = (IncCat.wave().update((x, y), (dx, dy)), wave(x + dx, y + dy));
                assert!((got - want).abs() < 1e-12, "at {x}, {y} by {dx}, {dy}: {got} vs {want}");
            }
        }
    }
}

/// A closure passed on as a value, not inlined.
#[cat]
fn passed_on(x: i64, y: i64) -> i64 {
    let f = |z: i64| z * x + y;
    let g = f;
    g(3) * x
}

#[test]
fn a_closure_value_updates_exactly() {
    for (x, y) in [(2, 5), (-1, 0), (9, -3)] {
        for (dx, dy) in [(0, 0), (1, 0), (0, -4), (-3, 7)] {
            assert_eq!(IncCat.passed_on().update((x, y), (dx, dy)), passed_on(x + dx, y + dy));
        }
    }
}

#[cat]
#[derive(Clone, Copy, Debug, Default, PartialEq, alux_shape::Shape)]
struct Point {
    x: i64,
    y: i64,
}

#[cat]
fn distance_squared(p: Point, q: Point) -> i64 {
    let dx = p.x - q.x;
    let dy = p.y - q.y;
    dx * dx + dy * dy
}

#[test]
fn a_struct_changes_by_its_fields_changes() {
    let (p, q) = (Point { x: 1, y: 2 }, Point { x: 4, y: -2 });
    let (dp, dq) = (Point { x: 3, y: -1 }, Point { x: 0, y: 5 });
    let moved = (Point { x: 4, y: 1 }, Point { x: 4, y: 3 });
    assert_eq!(IncCat.distance_squared().update((p, q), (dp, dq)), distance_squared(moved.0, moved.1));
}

#[cat]
#[derive(Clone, Copy, Debug, Default, PartialEq, alux_shape::Shape)]
enum Mode {
    Scaled(i64),
    #[default]
    Square,
}

/// A mode changes by a change of its scale, or by switching to the other mode, held as is.
impl Change for Mode {
    fn apply(self, change: Self) -> Self {
        match (self, change) {
            (Mode::Scaled(k), Mode::Scaled(dk)) => Mode::Scaled(k + dk),
            (_, change) => change,
        }
    }

    fn between(old: Self, new: Self) -> Self {
        match (old, new) {
            (Mode::Scaled(a), Mode::Scaled(b)) => Mode::Scaled(b - a),
            (_, new) => new,
        }
    }
}

#[cat]
fn shaped(mode: Mode, x: i64) -> i64 {
    match mode {
        Mode::Square => x * x,
        Mode::Scaled(k) => k * x,
    }
}

#[test]
fn an_enum_changes_within_its_alternative_or_switches() {
    let f = IncCat.shaped();
    // Within the alternative: `Scaled(5)` changed by `Scaled(2)` is `Scaled(7)`.
    assert_eq!(f.update((Mode::Scaled(5), 3), (Mode::Scaled(2), 1)), shaped(Mode::Scaled(7), 4));
    assert_eq!(f.update((Mode::Square, 3), (Mode::Square, -5)), shaped(Mode::Square, -2));
    // A switch holds the alternative switched to as is.
    assert_eq!(f.update((Mode::Square, 3), (Mode::Scaled(2), 1)), shaped(Mode::Scaled(2), 4));
    assert_eq!(f.update((Mode::Scaled(5), 3), (Mode::Square, 0)), shaped(Mode::Square, 3));
}

#[cat]
fn either_way(x: i64, y: i64) -> i64 {
    let m = if x < y { Mode::Scaled(y) } else { Mode::Square };
    shaped(m, x)
}

#[test]
fn a_computed_enum_updates_exactly() {
    for (x, y) in [(1, 5), (6, 2), (0, 0)] {
        for (dx, dy) in [(0, 0), (4, 0), (0, -6), (-3, 7), (9, 9)] {
            assert_eq!(IncCat.either_way().update((x, y), (dx, dy)), either_way(x + dx, y + dy), "{x} {y} {dx} {dy}");
        }
    }
}
