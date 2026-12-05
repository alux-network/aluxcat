//! Local functions: tangent lines compose to the tangent line of the composite.

use aluxcat_category::{Compose as _, Denote as _, cat};
use aluxcat_fn::Function;
use aluxcat_local::{Local, LocalCat};

/// The tangent line of `f` at each point, `f'` its derivative.
fn tangent(f: fn(f64) -> f64, df: fn(f64) -> f64) -> Local<f64, f64> {
    Local::new(move |&a| Function::new(move |x| f(a) + df(a) * (x - a)))
}

#[cat]
fn cubic(x: f64) -> f64 {
    x * x * x - x
}

#[test]
fn primitives_choose_themselves_everywhere() {
    for x in [-1.5, 0.0, 2.0] {
        assert!((LocalCat.denote(&LocalCat.cubic(), x) - cubic(x)).abs() < 1e-12);
    }
}

#[test]
fn tangents_compose_to_the_tangent_of_the_composite() {
    let square = tangent(|x| x * x, |x| 2.0 * x);
    let sine = tangent(f64::sin, f64::cos);
    let both = LocalCat.compose(sine, square);
    for a in [0.3, 1.0, -0.7] {
        let line = both.at(&a);
        // sin(a²) at a, sloped by its derivative 2a·cos(a²).
        assert!((line.call(a) - (a * a).sin()).abs() < 1e-12);
        let slope = line.call(a + 1.0) - line.call(a);
        assert!((slope - 2.0 * a * (a * a).cos()).abs() < 1e-12);
    }
}
