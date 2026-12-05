use crate::{FnCat, Function};
use alux_laws_check::SubjectLawsExt as _;
use aluxcat_array::{ArrayExt as _, array_laws};
use aluxcat_category::Denote as _;

fn arrows() -> [Function<i64, i64>; 3] {
    [Function::new(|x: i64| x + 1), Function::new(|x: i64| x * x), Function::new(|x: i64| -x)]
}

#[test]
fn projections_take_a_tabulation_apart() {
    FnCat::default
        .check()
        .inputs(|| [-3_i64, 0, 7].into_iter().map(|a| (arrows(), a)).collect())
        .inputs(|| vec![[1_i64, 2, 3], [0, -5, 9]])
        .obeys(array_laws::<FnCat, i64, i64, [i64; 3], 3>());
    FnCat::default
        .check()
        .inputs(|| {
            let [f, g, _] = arrows();
            vec![([f, g], 4_i64)]
        })
        .inputs(|| vec![[8_i64, -8]])
        .obeys(array_laws::<FnCat, i64, i64, [i64; 2], 2>());
    FnCat::default
        .check()
        .inputs(|| {
            let fives: [Function<i64, i64>; 5] = core::array::from_fn(|k| {
                let k = i64::try_from(k).expect("a small index");
                Function::new(move |x: i64| x * k)
            });
            vec![(fives, 6_i64)]
        })
        .inputs(|| vec![[1_i64, 1, 2, 3, 5]])
        .obeys(array_laws::<FnCat, i64, i64, [i64; 5], 5>());
}

#[test]
fn the_functor_terms_are_map_point_and_zip() {
    let square = FnCat.fmap::<i64, i64, _, _, _, 3>(Function::new(|x: i64| x * x));
    assert_eq!(FnCat.denote(&square, [1, -2, 3]), [1, 4, 9]);
    assert_eq!(FnCat.denote(&FnCat.point::<i64, 4>(), 7), [7; 4]);
    let minus = FnCat.zip_with::<i64, i64, i64, _, _, _, _, _, _, 3>(Function::new(|(a, b): (i64, i64)| a - b));
    assert_eq!(FnCat.denote(&minus, ([5, 5, 5], [1, 2, 3])), [4, 3, 2]);
}
