//! Converted functions run on uncertain inputs: the distribution of their outputs.

#![allow(clippy::float_cmp)]

use aluxcat_category::{Compose as _, Fork as _, cat};
use aluxcat_distribution::DistCat;

#[cat]
fn alarm(reading: f64, threshold: f64) -> bool {
    reading > threshold
}

#[cat]
fn both(a: bool, b: bool) -> bool {
    a && b
}

#[cat]
fn sum_of(a: f64, b: f64) -> f64 {
    a + b
}

#[test]
fn a_function_answers_its_value_with_certainty() {
    assert_eq!(DistCat.alarm().run((3.0, 2.0)), vec![(alarm(3.0, 2.0), 1.0)]);
    assert_eq!(DistCat.both().run((true, false)), vec![(both(true, false), 1.0)]);
    assert_eq!(DistCat.sum_of().run((1.5, 2.0)), vec![(sum_of(1.5, 2.0), 1.0)]);
}

#[test]
fn a_noisy_reading_raises_the_alarm_by_chance() {
    let reading = DistCat.uniform::<(), f64>(vec![1.0, 2.0, 3.0, 4.0]);
    let threshold = DistCat.uniform::<(), f64>(vec![2.5]);
    let raised = DistCat.compose(DistCat.alarm(), DistCat.fork(reading, threshold));
    assert_eq!(raised.probability((), |&b| b), 0.5);
}

#[test]
fn a_fork_samples_independently() {
    let coins = DistCat.fork(DistCat.bernoulli::<()>(0.5), DistCat.bernoulli::<()>(0.25));
    let heads = DistCat.compose(DistCat.both(), coins);
    assert_eq!(heads.run(()), vec![(true, 0.125), (false, 0.875)]);
}

#[test]
fn two_dice_sum_to_seven_a_sixth_of_the_time() {
    let die = || DistCat.uniform::<(), f64>((1..=6).map(f64::from).collect());
    let total = DistCat.compose(DistCat.sum_of(), DistCat.fork(die(), die()));
    assert!((total.probability((), |&t| t == 7.0) - 1.0 / 6.0).abs() < 1e-12);
    assert!((total.expectation(()) - 7.0).abs() < 1e-12);
}
