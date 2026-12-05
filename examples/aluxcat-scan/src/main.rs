//! Runs serial and parallel prefix sums written as ordinary Rust, and draws both circuits.

mod scan;

use aluxcat::category::Denote as _;
use aluxcat::circuit::CircuitCat;
use aluxcat::function::FnCat;
use scan::{Scan8Cat as _, Serial8Cat as _, adders, scan8, serial8};

// The points are dyadic, so every order of adding them gives the same sums exactly.
#[allow(clippy::float_cmp)]
fn main() {
    let points = [1.0, 2.0, 0.5, -1.0, 4.0, 0.0, 0.25, -3.0];
    println!("== run: the prefix sums of {points:?}");
    println!("serial   {:?}", FnCat.denote(&FnCat.serial8(), points));
    println!("parallel {:?}", FnCat.denote(&FnCat.scan8(), points));
    assert_eq!(serial8(points), scan8(points), "the plain functions agree");

    let (serial, parallel) = (CircuitCat.serial8().graph(), CircuitCat.scan8().graph());
    let ((sa, sd), (pa, pd)) = (adders(&serial), adders(&parallel));
    println!("\n== drawn: serial {sa} adders {sd} deep, parallel {pa} adders {pd} deep");
    println!("{}", parallel.dot());
}
