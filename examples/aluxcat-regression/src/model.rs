//! The model: a line and its squared error, as ordinary Rust converted to morphisms.

use alux_shape::Shape;
use aluxcat_ad::Scaled;
use aluxcat_category::cat;
use aluxcat_circuit::{Bus, Scalar, Wires};
use aluxcat_fn::Additive;

/// A line `y = w·x + b`.
#[cat]
#[derive(Clone, Copy, Debug, Default, PartialEq, Shape)]
pub struct Line {
    /// The slope.
    pub w: f64,
    /// The intercept, the bias.
    pub b: f64,
}

/// Lines sum by their coefficients, which is how gradients with respect to a line add up.
impl Additive for Line {
    fn zero() -> Self {
        Line { w: 0.0, b: 0.0 }
    }

    fn is_zero(&self) -> bool {
        self.w.is_zero() && self.b.is_zero()
    }

    fn plus(self, other: Self) -> Self {
        Line { w: self.w + other.w, b: self.b + other.b }
    }
}

/// The line at `x`.
#[cat]
pub fn predict(line: Line, x: f64) -> f64 {
    line.w * x + line.b
}

/// How far the line misses `(x, y)`, squared.
#[cat]
pub fn sq_err(line: Line, x: f64, y: f64) -> f64 {
    let e = predict(line, x) - y;
    e * e
}

/// A line scales coefficient by coefficient, for gradient descent.
impl Scaled for Line {
    fn scaled(self, s: f64) -> Self {
        Line { w: s * self.w, b: s * self.b }
    }
}

/// A line travels on its coefficients' wires when drawn as a circuit.
impl Wires for Line {
    fn bus(node: usize, next: &mut usize) -> Bus {
        <(f64, f64)>::bus(node, next)
    }

    fn scalars(out: &mut Vec<Scalar>) {
        <(f64, f64)>::scalars(out);
    }
}
