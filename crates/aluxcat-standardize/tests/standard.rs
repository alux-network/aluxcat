//! Converted functions over structs, run on standard forms.

#![allow(clippy::float_cmp)]

use aluxcat_category::{Denote as _, cat};
use aluxcat_stack::{Scalar, Stacked, Value};
use aluxcat_standardize::StdCat;

/// A point in the plane.
#[cat]
#[derive(Clone, Copy, Debug, PartialEq, alux_shape::Shape)]
struct Point {
    x: f64,
    y: f64,
}

/// A point's standard form is its fields'.
impl Stacked for Point {
    const SCALAR: Option<Scalar> = None;

    fn into_value(self) -> Value {
        (self.x, self.y).into_value()
    }

    fn from_value(value: Value) -> Self {
        let (x, y) = <(f64, f64)>::from_value(value);
        Point { x, y }
    }
}

#[cat]
fn rotated(p: Point) -> Point {
    Point { x: -p.y, y: p.x }
}

#[cat]
fn norm(p: Point) -> f64 {
    (p.x * p.x + p.y * p.y).sqrt()
}

#[test]
fn a_struct_is_standardized_to_its_fields() {
    let p = Point { x: 3.0, y: 4.0 };
    assert_eq!(StdCat.denote(&StdCat.rotated(), p), rotated(p));
    assert_eq!(StdCat.denote(&StdCat.norm(), p), norm(p));
    let standard = StdCat.rotated().call(p.into_value());
    assert_eq!(standard, (-4.0, 3.0).into_value());
}
