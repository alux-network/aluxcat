//! Trains a two-layer network to fit `y = |x₀ − x₁|`, which a single affine map cannot, and prints
//! the loss as it falls.

mod net;
mod train;

use net::Params;

/// A start with distinct units, so they learn distinct features.
pub const START: Params = (([[0.5, -0.4], [-0.3, 0.6], [0.2, 0.1]], [0.1, 0.1, 0.1]), ([0.4, 0.5, -0.2], 0.0));

/// Points on `|x₀ − x₁|`.
pub fn samples() -> Vec<([f64; 2], f64)> {
    let grid = [-1.0, -0.5, 0.0, 0.5, 1.0];
    grid.iter().flat_map(|&a| grid.iter().map(move |&b| ([a, b], f64::abs(a - b)))).collect()
}

fn main() {
    let samples = samples();
    let trace = train::train(START, &samples, 0.01, 2_000);
    for (step, p) in trace.iter().enumerate().step_by(250) {
        println!("step {step:>4}: loss {:.6}", train::loss(p, &samples).0);
    }
    let fitted = trace.last().expect("a step");
    for x in [[-1.0, 0.5], [0.25, 0.25], [1.0, -1.0]] {
        let (y, want) = (net::predict(*fitted, x), f64::abs(x[0] - x[1]));
        println!(
            "|{} − {}| = {want}: the network answers {y:.4}, off by {:.2e} squared",
            x[0],
            x[1],
            net::err_sqr(*fitted, x, want)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{START, samples, train};

    #[test]
    fn training_lowers_the_loss_tenfold() {
        let samples = samples();
        let trace = train::train(START, &samples, 0.01, 2_000);
        let (first, last) =
            (train::loss(&trace[0], &samples).0, train::loss(trace.last().expect("a step"), &samples).0);
        assert!(last * 10.0 < first, "loss went from {first} to {last}");
    }
}
