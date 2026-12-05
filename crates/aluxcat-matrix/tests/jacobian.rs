//! Derivatives whose linear maps are matrices: the Jacobian of a converted function.

#![allow(clippy::float_cmp)]

use aluxcat_ad::Ad;
use aluxcat_category::{Denote as _, cat};
use aluxcat_matrix::MatrixCat;

const AD: Ad<MatrixCat> = Ad(MatrixCat);

#[cat]
fn magnitude(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

#[cat]
fn polar(r: f64, t: f64) -> (f64, f64) {
    (r * t.cos(), r * t.sin())
}

fn close(got: &[Vec<f64>], want: &[Vec<f64>]) {
    let near = got.iter().flatten().zip(want.iter().flatten()).all(|(g, w)| (g - w).abs() < 1e-12);
    assert!(near && got.len() == want.len(), "got {got:?}, want {want:?}");
}

#[test]
fn the_gradient_is_one_row() {
    let (value, d) = AD.magnitude().at((3.0, 4.0));
    assert_eq!(value, magnitude(3.0, 4.0));
    close(d.rows(), &[vec![0.6, 0.8]]);
    close(d.transpose().rows(), &[vec![0.6], vec![0.8]]);
}

#[test]
fn the_jacobian_of_polar_coordinates() {
    let (r, t) = (2.0_f64, 0.5_f64);
    let (value, d) = AD.polar().at((r, t));
    assert_eq!(value, polar(r, t));
    close(d.rows(), &[vec![t.cos(), -r * t.sin()], vec![t.sin(), r * t.cos()]]);
    let (dx, dy) = MatrixCat.denote(&d, (1.0, 0.0));
    assert_eq!((dx, dy), (t.cos(), t.sin()));
}
