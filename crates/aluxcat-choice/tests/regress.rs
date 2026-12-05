//! Choosing parameters of converted functions, concat's `RegressChoice`.

// The chosen functions are exact where no parameter is fitted.
#![allow(clippy::float_cmp)]

use aluxcat_category::{Compose as _, cat};
use aluxcat_choice::ChoiceCat;

#[cat]
fn relu(x: f64) -> f64 {
    if x < 0.0 { 0.0 } else { x }
}

#[test]
fn primitives_have_no_parameters() {
    assert_eq!(ChoiceCat.relu().arity(), 0);
    assert_eq!(ChoiceCat.relu().call(&[], -2.0), relu(-2.0));
}

#[test]
fn composition_holds_the_parameters_of_both() {
    let line = || ChoiceCat.choose(2, |p: &[f64], x: f64| p[0] * x + p[1]);
    let twice = ChoiceCat.compose(line(), ChoiceCat.compose(ChoiceCat.relu(), line()));
    assert_eq!(twice.arity(), 4);
    // The first line's parameters come first: relu(2·3 − 1) · 10 + 4.
    assert_eq!(twice.call(&[2.0, -1.0, 10.0, 4.0], 3.0), 54.0);
}

#[test]
fn regression_chooses_the_line_the_samples_lie_on() {
    let line = ChoiceCat.choose(2, |p: &[f64], x: f64| p[0] * x + p[1]);
    let model = ChoiceCat.compose(ChoiceCat.relu(), line);
    let samples: Vec<(f64, f64)> = [0.5, 1.0, 2.0, 3.0, 4.0].iter().map(|&x| (x, 2.0 * x + 1.0)).collect();
    let p = model.fit(&samples, |got, want| (got - want) * (got - want), vec![0.5, 0.5], 0.01, 5_000);
    assert!((p[0] - 2.0).abs() < 1e-4 && (p[1] - 1.0).abs() < 1e-4, "chose {p:?}");
    for (x, y) in samples {
        assert!((model.call(&p, x) - y).abs() < 1e-3);
    }
}
