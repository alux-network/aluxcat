//! The fixed-point comparison keeps its reported results: medians over 32 seeds at 32 evaluations.

use aluxcat_deep::{
    Decoding, Radius, SplitMix64, Vector, flatten, loss, observe, probe_point, relative_error, samples, unflatten,
    value_loss,
};

fn median(mut xs: Vec<f64>) -> f64 {
    xs.sort_by(f64::total_cmp);
    f64::midpoint(xs[15], xs[16])
}

#[test]
fn the_reported_medians_hold() {
    let samples = samples();
    let at = probe_point();
    let (p, g) = (flatten(&at), flatten(&loss(&at, &samples).1));
    let mut oracle = |v: &Vector| value_loss(&unflatten(v), &samples);
    let (mut average, mut least) = (Vec::new(), Vec::new());
    for seed in 0..32 {
        let mut rng = SplitMix64(seed);
        let dirs: Vec<Vector> = (0..16).map(|_| rng.signs()).collect();
        let seen = observe(&mut oracle, &p, Radius::new(1e-4).expect("positive"), &dirs);
        let read = |d: Decoding| relative_error(&d.decode(&seen).expect("observations").estimate, &g);
        average.push(read(Decoding::Average));
        least.push(read(Decoding::LeastSquares));
    }
    let (a, l) = (median(average), median(least));
    assert!((a - 0.853).abs() < 5e-4, "averaging median {a}");
    assert!((l / 3.43e-8 - 1.0).abs() < 0.05, "least-squares median {l}");
}
