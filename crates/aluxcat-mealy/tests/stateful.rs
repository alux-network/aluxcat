//! A stateful converted function runs as the machine its step function states.

use aluxcat_category::cat;
use aluxcat_circuit::CircuitCat;
use aluxcat_mealy::MealyCat;
use aluxcat_num::{MinMax as _, Num as _};
use aluxcat_term::TermCat;
use aluxcat_traced::{RunSeq as _, SynchronousExt as _};

/// The sum so far.
#[cat]
fn running_sum(x: i64, #[state(0)] total: i64) -> (i64, i64) {
    let sum = total + x;
    (sum, sum)
}

/// An exponential moving average, halving the weight of the past each step.
#[cat]
fn smoothed(x: f64, #[state(0.0)] average: f64) -> (f64, f64) {
    let next = 0.5 * average + 0.5 * x;
    (next, next)
}

/// Whether the input rose since the last step.
#[cat]
fn rising(x: i64, #[state(0)] previous: i64) -> (bool, i64) {
    (x > previous, x)
}

/// Runs a step function over `xs` from `initial`, as plain Rust.
fn fold<A, B, C: Copy>(step: impl Fn(A, C) -> (B, C), initial: C, xs: Vec<A>) -> Vec<B> {
    let mut state = initial;
    xs.into_iter()
        .map(|x| {
            let (out, next) = step(x, state);
            state = next;
            out
        })
        .collect()
}

#[test]
fn a_stateful_function_runs_as_its_step_folded_over_the_stream() {
    let xs = vec![3, -1, 4, 1, 5, 9, 2, 6];
    assert_eq!(MealyCat.run(&MealyCat.running_sum(), xs.clone()), fold(running_sum, 0, xs.clone()));
    assert_eq!(MealyCat.run(&MealyCat.running_sum(), vec![1, 2, 3, 4]), [1, 3, 6, 10]);
    assert_eq!(MealyCat.run(&MealyCat.rising(), xs.clone()), fold(rising, 0, xs));

    let fs = vec![8.0, 8.0, 0.0, 4.0];
    assert_eq!(MealyCat.run(&MealyCat.smoothed(), fs.clone()), fold(smoothed, 0.0, fs));
    assert_eq!(MealyCat.run(&MealyCat.smoothed(), vec![8.0, 8.0]), [4.0, 6.0]);
}

#[test]
fn a_stateful_function_is_written_and_drawn_as_feedback() {
    assert_eq!(TermCat.running_sum().to_string(), "feedback 0 ((exr △ exr) ∘ (id △ add ∘ (exr △ exl)))");
    let graph = CircuitCat.running_sum().graph();
    let labels: Vec<_> = graph.nodes().iter().map(|node| node.label.as_str()).collect();
    assert_eq!(labels, ["In", "state 0", "+", "Out"]);
}

/// A running sum through a closure passed on as a value, not inlined.
#[cat]
fn summed_through(x: i64, #[state(0)] total: i64) -> (i64, i64) {
    let add_total = |y: i64| y + total;
    let g = add_total;
    let sum = g(x);
    (sum, sum)
}

#[test]
fn a_closure_value_runs_within_a_step() {
    let xs = vec![3, -1, 4, 1, 5, 9, 2, 6];
    assert_eq!(MealyCat.run(&MealyCat.summed_through(), xs.clone()), fold(summed_through, 0, xs.clone()));
    assert_eq!(fold(summed_through, 0, xs.clone()), fold(running_sum, 0, xs));
}

#[test]
fn a_scan_answers_each_running_value() {
    let sums = MealyCat.scanl(0.0, MealyCat.add());
    assert_eq!(MealyCat.run(&sums, vec![1.0, 2.0, 3.5]), vec![1.0, 3.0, 6.5]);
    let maxima = MealyCat.scanl(f64::NEG_INFINITY, MealyCat.max());
    assert_eq!(MealyCat.run(&maxima, vec![1.0, -2.0, 4.0, 3.0]), vec![1.0, 1.0, 4.0, 4.0]);
}
