//! The samples and the starting parameters.

use crate::net::Params;

/// A start with distinct units, so they learn distinct features.
pub const START: Params = (([[0.5, -0.4], [-0.3, 0.6], [0.2, 0.1]], [0.1, 0.1, 0.1]), ([0.4, 0.5, -0.2], 0.0));

/// Points on `|x₀ − x₁|`: the 5 × 5 grid over `{−1, −½, 0, ½, 1}`.
pub fn samples() -> Vec<([f64; 2], f64)> {
    let grid = [-1.0, -0.5, 0.0, 0.5, 1.0];
    grid.iter().flat_map(|&a| grid.iter().map(move |&b| ([a, b], f64::abs(a - b)))).collect()
}

/// Where the probes are read: [`START`] with 0.013 added to each hidden bias, which moves every hidden
/// preactivation on the grid off the `ReLU` kink (`START` has one exactly at 0).
pub fn probe_point() -> Params {
    let ((w, b), out) = START;
    ((w, b.map(|b| b + 0.013)), out)
}
