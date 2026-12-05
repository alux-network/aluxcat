//! Interval analyses of converted functions hold every value the functions answer.

use aluxcat_category::cat;
use aluxcat_interval::{Bounded, IntervalCat, Iv};

#[cat]
fn square_plus(x: f64, y: f64) -> f64 {
    x * x + y
}

#[cat]
fn wave(x: f64) -> f64 {
    (x * x).sin() + x.cos()
}

#[cat]
fn relu(x: f64) -> f64 {
    if x > 0.0 { x } else { 0.0 }
}

#[cat]
fn clamp(x: f64, low: f64, high: f64) -> f64 {
    x.max(low).min(high)
}

#[cat]
fn ratio(x: f64, y: f64) -> f64 {
    (x + 1.0) / (y * y + 1.0) - x.exp()
}

/// `steps + 1` evenly spaced numbers from `lo` to `hi`.
fn grid(lo: f64, hi: f64, steps: u32) -> Vec<f64> {
    (0..=steps).map(|i| lo + (hi - lo) * f64::from(i) / f64::from(steps)).collect()
}

fn holds(bounds: &Iv, value: f64) {
    let point = value.point();
    assert!(bounds.includes(&point), "{point:?} is outside {bounds:?}");
}

#[test]
fn every_value_of_a_polynomial_lies_within_its_bounds() {
    let bounds = IntervalCat.square_plus().bounds(Iv::pair(Iv::range(-1.0, 2.0), Iv::range(0.0, 0.5)));
    for x in grid(-1.0, 2.0, 30) {
        for y in grid(0.0, 0.5, 5) {
            holds(&bounds, square_plus(x, y));
        }
    }
    // `x * x` is bounded as the product of two independent ranges: [-2, 4], not [0, 4].
    assert_eq!(bounds, Iv::range(-2.0, 4.5));
}

#[test]
fn every_value_of_a_wave_lies_within_its_bounds() {
    for (lo, hi) in [(-0.5, 0.5), (1.0, 1.4), (-3.0, 3.0)] {
        let bounds = IntervalCat.wave().bounds(Iv::range(lo, hi));
        for x in grid(lo, hi, 200) {
            holds(&bounds, wave(x));
        }
    }
}

#[test]
fn a_certain_condition_takes_one_branch() {
    assert_eq!(IntervalCat.relu().bounds(Iv::range(1.0, 3.0)), Iv::range(1.0, 3.0));
    assert_eq!(IntervalCat.relu().bounds(Iv::range(-3.0, -1.0)), Iv::range(0.0, 0.0));
    // An uncertain condition takes the hull of both branches: [-1, 3], where the function answers [0, 3].
    assert_eq!(IntervalCat.relu().bounds(Iv::range(-1.0, 3.0)), Iv::range(-1.0, 3.0));
    for x in grid(-1.0, 3.0, 20) {
        holds(&IntervalCat.relu().bounds(Iv::range(-1.0, 3.0)), relu(x));
    }
}

#[test]
fn clamping_bounds_the_result_by_the_limits() {
    let bounds = IntervalCat
        .clamp()
        .bounds(Iv::pair(Iv::range(-10.0, 10.0), Iv::pair(Iv::range(0.0, 0.0), Iv::range(1.0, 1.0))));
    assert_eq!(bounds, Iv::range(0.0, 1.0));
    for x in grid(-10.0, 10.0, 40) {
        holds(&bounds, clamp(x, 0.0, 1.0));
    }
}

#[test]
fn every_value_of_a_ratio_lies_within_its_bounds() {
    let input = Iv::pair(Iv::range(-1.0, 1.0), Iv::range(-2.0, 2.0));
    let bounds = IntervalCat.ratio().bounds(input);
    for x in grid(-1.0, 1.0, 20) {
        for y in grid(-2.0, 2.0, 20) {
            holds(&bounds, ratio(x, y));
        }
    }
}

/// A closure passed on as a value, not inlined: `apply ∘ (curry … △ …)`.
#[cat]
fn scaled(x: f64) -> f64 {
    let f = |y: f64| y * x;
    let g = f;
    g(2.0) + x
}

#[test]
fn a_closure_value_bounds_as_its_body_does() {
    let bounds = IntervalCat.scaled().bounds(Iv::range(1.0, 3.0));
    assert_eq!(bounds, Iv::range(3.0, 9.0));
    for x in grid(1.0, 3.0, 8) {
        holds(&bounds, scaled(x));
    }
}

#[cat]
fn digits(n: i64, base: i64) -> (i64, i64) {
    (n / base, n % base)
}

// `as` is the conversion the macro reads.
#[allow(clippy::cast_possible_truncation, clippy::cast_lossless)]
#[cat]
fn rounded(x: f64) -> f64 {
    (x as i32) as f64
}

#[test]
fn every_quotient_and_remainder_lies_within_their_bounds() {
    for (lo, hi, c, d) in [(-20, 17, 3, 5), (-20, 17, -4, 6), (5, 9, -3, -1), (-9, -5, 2, 2)] {
        let bounds = IntervalCat.digits().bounds(Iv::pair(lo.point().hull(hi.point()), c.point().hull(d.point())));
        for n in lo..=hi {
            for base in (c..=d).filter(|base| *base != 0) {
                let (q, r) = digits(n, base);
                assert!(bounds.includes(&(q, r).point()), "{n}, {base}: {:?} outside {bounds:?}", (q, r));
            }
        }
    }
}

#[test]
fn a_conversion_truncates_its_bounds() {
    assert_eq!(IntervalCat.rounded().bounds(Iv::range(-2.5, 3.75)), Iv::range(-2.0, 3.0));
    for x in grid(-2.5, 3.75, 50) {
        holds(&IntervalCat.rounded().bounds(Iv::range(-2.5, 3.75)), rounded(x));
    }
}
