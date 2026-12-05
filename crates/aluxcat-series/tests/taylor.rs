//! Taylor coefficients of converted functions, against the series calculus states.

use aluxcat_category::cat;
use aluxcat_series::SeriesCat;

const S: SeriesCat = SeriesCat { order: 6 };

#[cat]
fn wave(x: f64) -> f64 {
    (x * x).sin()
}

#[cat]
fn growth(x: f64) -> f64 {
    x.exp() / (1.0 + x)
}

#[cat]
fn root(x: f64) -> f64 {
    (1.0 + x).sqrt() * (1.0 + x).ln()
}

fn close(got: &[f64], want: &[f64]) {
    assert!(got.iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-12), "got {got:?}, want {want:?}");
}

#[test]
fn the_series_of_sin_x_squared() {
    // sin(x²) = x² − x⁶/6 + …
    close(&S.taylor(&S.wave(), 0.0), &[0.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
    assert!(wave(0.0).abs() < 1e-12);
}

#[test]
fn the_series_of_a_quotient() {
    // eˣ / (1 + x) = 1 + x²/2 − x³/3 + 3x⁴/8 − 11x⁵/30 + …
    close(&S.taylor(&S.growth(), 0.0), &[1.0, 0.0, 0.5, -1.0 / 3.0, 3.0 / 8.0, -11.0 / 30.0]);
    assert!((growth(0.0) - 1.0).abs() < 1e-12);
}

#[test]
fn coefficients_at_a_point_are_derivatives_over_factorials() {
    // At a = 2: f = √3 ln 3, and f′ = (ln 3 + 2) / (2√3).
    let cs = S.taylor(&S.root(), 2.0);
    let (r, l) = (3.0_f64.sqrt(), 3.0_f64.ln());
    close(&cs[..2], &[r * l, (l + 2.0) / (2.0 * r)]);
    assert!((root(2.0) - r * l).abs() < 1e-12);
}
