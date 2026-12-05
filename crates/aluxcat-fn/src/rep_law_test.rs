use crate::FnCat;
use alux_laws_check::SubjectLawsExt as _;
use alux_shape::{Shape, Sum2};
use aluxcat_rep::{alternatives_laws, fields_laws};

#[derive(Clone, Debug, PartialEq, Shape)]
struct Point {
    x: i64,
    y: i64,
}

#[derive(Clone, Debug, PartialEq, Shape)]
enum Reading {
    Celsius(i64),
    Missing,
}

#[test]
fn a_struct_is_its_fields() {
    FnCat::default
        .check()
        .inputs(|| vec![Point { x: 0, y: 0 }, Point { x: -3, y: 7 }])
        .inputs(|| vec![(1_i64, 2_i64), (-5, 0)])
        .obeys(fields_laws::<FnCat, Point, (i64, i64)>());
}

#[test]
fn an_enum_is_its_alternatives() {
    FnCat::default
        .check()
        .inputs(|| vec![Reading::Celsius(21), Reading::Missing])
        .inputs(|| vec![Sum2::<i64, ()>::A(-4), Sum2::B(())])
        .obeys(alternatives_laws::<FnCat, Reading, Sum2<i64, ()>>());
}

#[derive(Clone, Debug, PartialEq, Shape)]
struct Sample {
    at: f64,
    value: i64,
    ok: bool,
}

#[test]
fn a_struct_of_three_fields_is_their_nested_product() {
    FnCat::default
        .check()
        .inputs(|| vec![Sample { at: 0.5, value: 3, ok: true }])
        .inputs(|| vec![(1.5_f64, (-2_i64, false))])
        .obeys(fields_laws::<FnCat, Sample, (f64, (i64, bool))>());
}

#[derive(Clone, Debug, PartialEq, Shape)]
enum Signal {
    Off,
    Level(f64),
    Count(i64),
}

#[test]
fn an_enum_of_three_is_its_nested_alternatives() {
    FnCat::default
        .check()
        .inputs(|| vec![Signal::Off, Signal::Level(0.5), Signal::Count(-3)])
        .inputs(|| vec![Sum2::<(), Sum2<f64, i64>>::B(Sum2::B(7)), Sum2::A(())])
        .obeys(alternatives_laws::<FnCat, Signal, Sum2<(), Sum2<f64, i64>>>());
}
