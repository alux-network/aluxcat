use crate::{Mealy, MealyCat};
use alux_laws_check::SubjectLawsExt as _;
use aluxcat_category::{Compose as _, Fork as _};
use aluxcat_fn::Function;
use aluxcat_num::Num as _;
use aluxcat_traced::{Delay as _, Feedback as _, RunSeq as _, delay_laws, feedback_laws, stream_category_laws};

fn streams() -> Vec<Vec<i64>> {
    vec![vec![], vec![4], vec![1, 2, 3, 4, 5], vec![-3, 0, 9, 9]]
}

fn pure_arrows() -> Vec<Mealy<i64, i64>> {
    vec![Mealy::pure(Function::new(|x: i64| x + 1)), Mealy::pure(Function::new(|x: i64| x * x))]
}

/// A running sum: each step answers the input plus the state, and keeps that as the next state.
fn running_sum() -> Mealy<i64, i64> {
    let cat = MealyCat;
    cat.feedback(0, cat.fork(cat.add(), cat.add()))
}

fn arrows() -> Vec<Mealy<i64, i64>> {
    let cat = MealyCat;
    let mut arrows = pure_arrows();
    arrows.push(cat.delay(7));
    arrows.push(running_sum());
    arrows.push(cat.compose(running_sum(), cat.delay(1)));
    arrows
}

#[test]
fn a_delay_shifts_by_one_step() {
    MealyCat::default
        .check()
        .inputs(|| streams().into_iter().map(|xs| (-1_i64, xs)).collect())
        .obeys(delay_laws::<MealyCat, i64>());
}

#[test]
fn feedback_is_state_through_a_delay() {
    MealyCat::default
        .check()
        .inputs(|| {
            arrows().into_iter().flat_map(|f| streams().into_iter().map(move |xs| (f.clone(), 3_i64, xs))).collect()
        })
        .inputs(|| streams().into_iter().map(|xs| (5_i64, xs)).collect())
        .obeys(feedback_laws::<MealyCat, i64, i64, i64, (i64, i64), (i64, i64)>());
}

#[test]
fn machines_obey_the_category_laws_over_whole_runs() {
    MealyCat::default
        .check()
        .inputs(|| arrows().into_iter().flat_map(|f| streams().into_iter().map(move |xs| (f.clone(), xs))).collect())
        .inputs(|| {
            let mut cases = Vec::new();
            for f in arrows() {
                for g in arrows() {
                    for h in arrows() {
                        cases.extend(streams().into_iter().map(|xs| (f.clone(), g.clone(), h.clone(), xs)));
                    }
                }
            }
            cases
        })
        .inputs(|| {
            let mut cases = Vec::new();
            for f in arrows() {
                for g in arrows() {
                    cases.extend(streams().into_iter().map(|xs| (f.clone(), g.clone(), xs)));
                }
            }
            cases
        })
        .obeys(stream_category_laws::<MealyCat, i64, (i64, i64)>());
}

#[test]
fn a_running_sum_sums_as_it_runs() {
    assert_eq!(MealyCat.run(&running_sum(), vec![1, 2, 3, 4]), [1, 3, 6, 10]);
    let delayed = MealyCat.compose(running_sum(), MealyCat.delay(100));
    assert_eq!(MealyCat.run(&delayed, vec![1, 2, 3]), [100, 101, 103]);
}
