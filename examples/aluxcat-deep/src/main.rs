//! Trains a two-layer network to fit `y = |x₀ − x₁|`, which a single affine map cannot, and prints
//! the loss as it falls.

use aluxcat_deep::{START, err_sqr, loss, predict, samples, train};

fn main() {
    let samples = samples();
    let trace = train(START, &samples, 0.01, 2_000);
    for (step, p) in trace.iter().enumerate().step_by(250) {
        println!("step {step:>4}: loss {:.6}", loss(p, &samples).0);
    }
    let fitted = trace.last().expect("a step");
    for x in [[-1.0, 0.5], [0.25, 0.25], [1.0, -1.0]] {
        let (y, want) = (predict(*fitted, x), f64::abs(x[0] - x[1]));
        println!(
            "|{} − {}| = {want}: the network answers {y:.4}, off by {:.2e} squared",
            x[0],
            x[1],
            err_sqr(*fitted, x, want)
        );
    }
}

#[cfg(test)]
mod tests {
    use aluxcat_deep::{START, loss, samples, train};

    #[test]
    fn training_lowers_the_loss_tenfold() {
        let samples = samples();
        let trace = train(START, &samples, 0.01, 2_000);
        let (first, last) = (loss(&trace[0], &samples).0, loss(trace.last().expect("a step"), &samples).0);
        assert!(last * 10.0 < first, "loss went from {first} to {last}");
    }
}
