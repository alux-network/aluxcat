//! Isomorphisms over functions: each direction undoes the other.

#![allow(clippy::float_cmp)]

use aluxcat_category::{Compose as _, Denote as _, Identity as _, cat};
use aluxcat_fn::FnCat;
use aluxcat_iso::IsoCat;

const ISO: IsoCat<FnCat> = IsoCat(FnCat);

#[cat]
#[derive(Clone, Copy, Debug, PartialEq, alux_shape::Shape)]
struct Point {
    x: f64,
    y: f64,
}

#[test]
fn a_composite_is_undone_in_the_opposite_order() {
    let iso = ISO.compose(ISO.cross(ISO.negate(), ISO.id()), ISO.swap::<f64, f64>());
    let there = ISO.denote(&iso, (2.0, 5.0));
    assert_eq!(there, (-5.0, 2.0));
    assert_eq!(FnCat.denote(&iso.rev, there), (2.0, 5.0));
}

#[test]
fn a_struct_is_isomorphic_to_its_fields() {
    let iso = ISO.fields::<Point, (f64, f64)>();
    let p = Point { x: 1.0, y: -3.0 };
    assert_eq!(FnCat.denote(&iso.rev, ISO.denote(&iso, p)), p);
}

#[test]
fn via_carries_a_change_along_an_isomorphism() {
    // Swapping a point's fields, made on the pair it is.
    let swap_fields = ISO.via(ISO.swap::<f64, f64>(), ISO.fields::<Point, (f64, f64)>());
    let p = Point { x: 1.0, y: -3.0 };
    assert_eq!(ISO.denote(&swap_fields, p), Point { x: -3.0, y: 1.0 });
    assert_eq!(FnCat.denote(&swap_fields.rev, Point { x: -3.0, y: 1.0 }), p);
}
