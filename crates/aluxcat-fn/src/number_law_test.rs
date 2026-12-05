use crate::FnCat;
use alux_laws_check::SubjectLawsExt as _;
use aluxcat_category::{CartesianExt as _, Compose as _, Denote as _, Exr as _, Fork as _};
use aluxcat_num::{
    Equality as _, Fractional as _, ImplicationExt as _, Num as _, NumExt as _, conditional_laws, equality_laws,
    floating_inverse_laws, floating_laws, fractional_laws, implies_laws, logic_laws, min_max_laws, num_laws,
    order_laws,
};

fn bools() -> Vec<bool> {
    vec![false, true]
}

fn bool_pairs() -> Vec<(bool, bool)> {
    bools().into_iter().flat_map(|a| bools().into_iter().map(move |b| (a, b))).collect()
}

fn ints() -> Vec<i64> {
    vec![-7, -1, 0, 1, 42]
}

fn int_pairs() -> Vec<(i64, i64)> {
    ints().into_iter().flat_map(|a| ints().into_iter().map(move |b| (a, b))).collect()
}

/// Divisors that are powers of two, on which multiplying by a reciprocal is exact, and zero, on which
/// the law's precondition does not hold.
fn float_pairs() -> Vec<(f64, f64)> {
    let floats = [-4.0, 0.0, 0.5, 1.0, 3.0, 8.0];
    floats.into_iter().flat_map(|a| [-2.0, 0.0, 0.25, 1.0, 16.0].into_iter().map(move |b| (a, b))).collect()
}

#[test]
fn logic_is_a_boolean_algebra() {
    FnCat::default.check().inputs(bools).inputs(bool_pairs).obeys(logic_laws::<FnCat, bool, (bool, bool)>());
}

#[test]
fn a_choice_picks_by_its_condition() {
    FnCat::default
        .check()
        .inputs(|| bools().into_iter().flat_map(|c| int_pairs().into_iter().map(move |p| (c, p))).collect())
        .obeys(conditional_laws::<FnCat, i64, bool, (i64, i64), (bool, (i64, i64))>());
}

#[test]
fn equality_tells_equal_integers() {
    FnCat::default.check().inputs(int_pairs).obeys(equality_laws::<FnCat, i64, bool, (i64, i64)>());
}

#[test]
fn integers_are_one_order() {
    FnCat::default.check().inputs(int_pairs).obeys(order_laws::<FnCat, i64, bool, (i64, i64), (bool, bool)>());
}

#[test]
fn integers_are_a_ring() {
    FnCat::default.check().inputs(ints).inputs(int_pairs).obeys(num_laws::<FnCat, i64, (i64, i64)>());
}

#[test]
fn floats_divide_by_multiplying_the_reciprocal() {
    FnCat::default.check().inputs(float_pairs).obeys(fractional_laws::<FnCat, f64, (f64, f64), bool, (bool, bool)>());
}

/// Numbers across the elementary functions' domains: negative, zero, tiny, huge, and past where
/// `exp` overflows.
fn wide_floats() -> Vec<f64> {
    vec![-800.0, -3.5, -1.0, -1e-300, 0.0, 1e-300, 0.25, 1.0, 2.0, core::f64::consts::PI, 710.0, 1e300]
}

fn wide_float_pairs() -> Vec<(f64, f64)> {
    wide_floats().into_iter().flat_map(|a| wide_floats().into_iter().map(move |b| (a, b))).collect()
}

#[test]
fn the_elementary_functions_keep_order_sign_and_symmetry() {
    FnCat::default.check().inputs(wide_floats).inputs(wide_float_pairs).obeys(floating_laws::<
        FnCat,
        f64,
        (f64, f64),
        bool,
        (bool, bool),
    >());
}

#[test]
fn the_inverse_equations_hold_up_to_rounding() {
    FnCat::default
        .check()
        .inputs(wide_floats)
        .obeys(floating_inverse_laws::<FnCat, f64, (f64, f64), bool, (bool, bool)>());
}

#[test]
fn implication_is_its_truth_table() {
    FnCat::default.check().inputs(bool_pairs).obeys(implies_laws::<FnCat, bool, (bool, bool)>());
}

#[test]
fn the_precondition_is_what_lets_division_by_zero_pass() {
    let cat = FnCat;
    let spelled = || cat.compose(cat.mul(), cat.second::<f64, f64, f64>(cat.recip()));
    let equation = || cat.agree(cat.divide(), spelled());
    let nonzero = cat.compose(cat.not_equal(), cat.fork(cat.exr(), cat.compose(cat.zero(), cat.exr())));
    let guarded = cat.guarded(nonzero, equation());

    // 0 / 0 is NaN and 0 · recip 0 is 0 · ∞, also NaN, and NaN is not NaN.
    assert!(!cat.denote(&equation(), (0.0, 0.0)), "the bare equation fails at b = 0");
    assert!(cat.denote(&guarded, (0.0, 0.0)), "the guarded law holds there, vacuously");
    assert!(cat.denote(&guarded, (3.0, 0.25)), "and holds by its equation where b ≠ 0");
}

#[test]
fn min_and_max_are_the_pair_in_order() {
    FnCat::default.check().inputs(int_pairs).obeys(min_max_laws::<FnCat, i64, (i64, i64)>());
}

#[test]
fn division_by_zero_is_counted_as_vacuous() {
    let verdicts = FnCat::default.check().inputs(float_pairs).verdicts(&fractional_laws::<
        FnCat,
        f64,
        (f64, f64),
        bool,
        (bool, bool),
    >());
    let [verdict] = verdicts.as_slice() else { panic!("one law, not {verdicts:?}") };
    let zero_divisors = float_pairs().iter().filter(|(_, b)| *b == 0.0).count();
    assert!(verdict.broke.is_none(), "{verdict:?}");
    assert_eq!((verdict.reached, verdict.vacuous), (float_pairs().len(), zero_divisors), "{verdict:?}");
}
