use crate::FnCat;
use alux_laws_check::SubjectLawsExt as _;
use aluxcat_linear::{jam_laws, scale_laws, unject_laws, zero_laws};

fn ints() -> Vec<i64> {
    vec![-7, 0, 1, 42]
}

#[test]
fn the_zero_map_forgets_its_input() {
    FnCat::default.check().inputs(|| vec![(1_i64, 2_i64), (-3, 9)]).obeys(zero_laws::<FnCat, i64, (i64, f64)>());
}

#[test]
fn scaling_composes_by_the_product() {
    FnCat::default
        .check()
        .inputs(|| ints().into_iter().flat_map(|s| ints().into_iter().map(move |t| (s, t, 3_i64))).collect())
        .obeys(scale_laws::<FnCat, i64>());
}

#[test]
fn summing_with_zero_is_the_identity() {
    FnCat::default.check().inputs(ints).obeys(jam_laws::<FnCat, i64, (i64, i64)>());
}

#[test]
fn projecting_an_injection_is_the_identity() {
    FnCat::default.check().inputs(|| vec![(3_i64, 2.5_f64), (0, -1.0)]).obeys(unject_laws::<FnCat, i64, f64>());
}
