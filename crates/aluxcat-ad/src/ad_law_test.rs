use crate::{Ad, Diff};
use alux_laws_check::SubjectLawsExt as _;
use aluxcat_category::{composition_laws, fork_laws, identity_laws, product_laws};
use aluxcat_fn::{FnCat, Function};
use aluxcat_num::{floating_laws, num_laws, order_laws};

type Dfn = Diff<i64, i64, Function<i64, i64>>;

fn ints() -> Vec<i64> {
    vec![-7, 0, 1, 42]
}

fn pairs() -> Vec<(i64, i64)> {
    ints().into_iter().flat_map(|a| ints().into_iter().map(move |b| (a, b))).collect()
}

fn arrows() -> Vec<Dfn> {
    vec![
        Diff::new(|x| (x + 1, Function::new(|dx| dx))),
        Diff::new(|x| (x * x, Function::new(move |dx| 2 * x * dx))),
        Diff::new(|x: i64| (-x, Function::new(|dx: i64| -dx))),
    ]
}

fn subject() -> Ad<FnCat> {
    Ad(FnCat)
}

#[test]
fn values_obey_the_category_laws() {
    subject
        .check()
        .inputs(|| arrows().into_iter().flat_map(|f| ints().into_iter().map(move |a| (f.clone(), a))).collect())
        .obeys(identity_laws::<Ad<FnCat>, i64, i64>());
    subject
        .check()
        .inputs(|| {
            let mut cases = Vec::new();
            for f in arrows() {
                for g in arrows() {
                    for h in arrows() {
                        cases.extend(ints().into_iter().map(|a| (f.clone(), g.clone(), h.clone(), a)));
                    }
                }
            }
            cases
        })
        .obeys(composition_laws::<Ad<FnCat>, i64, i64, i64, i64>());
    subject
        .check()
        .inputs(|| {
            let mut cases = Vec::new();
            for f in arrows() {
                for g in arrows() {
                    cases.extend(ints().into_iter().map(|a| (f.clone(), g.clone(), a)));
                }
            }
            cases
        })
        .obeys(fork_laws::<Ad<FnCat>, i64, i64, i64>());
    subject.check().inputs(pairs).obeys(product_laws::<Ad<FnCat>, i64, i64, (i64, i64)>());
}

#[test]
fn values_obey_the_arithmetic_and_order_laws() {
    subject.check().inputs(ints).inputs(pairs).obeys(num_laws::<Ad<FnCat>, i64, (i64, i64)>());
    subject.check().inputs(pairs).obeys(order_laws::<Ad<FnCat>, i64, bool, (i64, i64), (bool, bool)>());
}

fn floats() -> Vec<f64> {
    vec![-800.0, -1.0, 0.0, 1e-300, 0.25, 2.0, 710.0]
}

fn float_pairs() -> Vec<(f64, f64)> {
    floats().into_iter().flat_map(|a| floats().into_iter().map(move |b| (a, b))).collect()
}

#[test]
fn values_obey_the_elementary_function_laws() {
    subject.check().inputs(floats).inputs(float_pairs).obeys(floating_laws::<
        Ad<FnCat>,
        f64,
        (f64, f64),
        bool,
        (bool, bool),
    >());
}
