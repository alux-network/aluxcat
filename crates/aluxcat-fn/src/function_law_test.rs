use crate::{FnCat, Function};
use alux_laws_check::SubjectLawsExt as _;
use alux_shape::Sum2;
use aluxcat_category::{
    Category, Compose, Denote, Identity, closed_laws, composition_laws, constant_laws, coproduct_laws,
    distributive_laws, fork_laws, identity_laws, join_laws, product_laws, terminal_laws,
};

type Hom<A, B> = Function<A, B>;

fn ints() -> Vec<i64> {
    vec![-7, 0, 1, 42]
}

fn arrows() -> Vec<Hom<i64, i64>> {
    vec![Function::new(|x: i64| x + 1), Function::new(|x: i64| x * 2), Function::new(|x: i64| -x), Function::new(|_| 5)]
}

fn pairs() -> Vec<(i64, i64)> {
    ints().into_iter().flat_map(|a| ints().into_iter().map(move |b| (a, b))).collect()
}

#[test]
fn identity_is_neutral() {
    FnCat::default
        .check()
        .inputs(|| arrows().into_iter().flat_map(|f| ints().into_iter().map(move |a| (f.clone(), a))).collect())
        .obeys(identity_laws::<FnCat, i64, i64>());
}

#[test]
fn composition_is_associative() {
    FnCat::default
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
        .obeys(composition_laws::<FnCat, i64, i64, i64, i64>());
}

#[test]
fn projections_take_a_fork_apart() {
    FnCat::default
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
        .obeys(fork_laws::<FnCat, i64, i64, i64>());
}

#[test]
fn a_product_is_its_projections() {
    FnCat::default.check().inputs(pairs).obeys(product_laws::<FnCat, i64, i64, (i64, i64)>());
}

#[test]
fn the_unit_is_terminal() {
    FnCat::default
        .check()
        .inputs(|| {
            let f: Hom<i64, ()> = Function::new(|_| ());
            ints().into_iter().map(|a| (f.clone(), a)).collect()
        })
        .obeys(terminal_laws::<FnCat, i64, ()>());
}

#[test]
fn injections_take_a_join_apart() {
    FnCat::default
        .check()
        .inputs(|| {
            let mut cases = Vec::new();
            for f in arrows() {
                for g in arrows() {
                    cases.extend(pairs().into_iter().map(|(a, b)| (f.clone(), g.clone(), a, b)));
                }
            }
            cases
        })
        .obeys(join_laws::<FnCat, i64, i64, i64>());
}

#[test]
fn a_coproduct_is_its_injections() {
    FnCat::default
        .check()
        .inputs(|| ints().into_iter().flat_map(|a| [Sum2::A(a), Sum2::B(a)]).collect())
        .obeys(coproduct_laws::<FnCat, i64, i64, Sum2<i64, i64>>());
}

#[test]
fn a_constant_answers_its_value() {
    FnCat::default.check().inputs(pairs).obeys(constant_laws::<FnCat, i64, i64>());
}

#[test]
fn uncurrying_undoes_currying() {
    FnCat::default
        .check()
        .inputs(|| {
            let fs: Vec<Hom<(i64, i64), i64>> =
                vec![Function::new(|(a, b)| a + b), Function::new(|(a, b)| a * b - a), Function::new(|(a, _)| a)];
            fs.into_iter().flat_map(|f| pairs().into_iter().map(move |p| (f.clone(), p))).collect()
        })
        .obeys(closed_laws::<FnCat, i64, i64, i64, (i64, i64)>());
}

#[test]
fn products_distribute_over_coproducts() {
    FnCat::default.check().inputs(|| pairs().into_iter().map(|p| (p, p)).collect()).obeys(distributive_laws::<
        FnCat,
        i64,
        i64,
        i64,
        (i64, i64),
        (i64, i64),
        Sum2<(i64, i64), (i64, i64)>,
    >());
}

/// Rust functions with an identity that is off by one, built wrong on purpose.
#[derive(Default)]
struct OffByOne;

impl Category for OffByOne {
    type Hom<A, B> = Function<A, B>;
}

impl Identity<i64> for OffByOne {
    fn id(&self) -> Function<i64, i64> {
        Function::new(|x| x + 1)
    }
}

impl Compose<i64, i64, i64> for OffByOne {
    fn compose(&self, g: Function<i64, i64>, f: Function<i64, i64>) -> Function<i64, i64> {
        FnCat.compose(g, f)
    }
}

impl Denote<i64, i64> for OffByOne {
    fn denote(&self, f: &Function<i64, i64>, a: i64) -> i64 {
        f.call(a)
    }
}

#[test]
fn an_identity_that_changes_its_input_is_caught() {
    OffByOne::default
        .check()
        .inputs(|| arrows().into_iter().flat_map(|f| ints().into_iter().map(move |a| (f.clone(), a))).collect())
        .caught_by(identity_laws::<OffByOne, i64, i64>());
}
