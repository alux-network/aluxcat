use crate::{Term, TermCat, Typed};
use aluxcat_category::{
    CartesianExt as _, ClosedExt as _, CocartesianExt as _, Compose as _, Constant as _, Curry, Exl, Exr, Fork as _,
    Identity as _,
};
use aluxcat_num::{Equality as _, Fractional as _, ImplicationExt as _, Num, NumExt as _, OrderExt as _};
use aluxcat_traced::{Delay as _, Feedback as _};

fn id() -> Typed<u8, u8> {
    TermCat.id()
}

#[test]
fn derived_terms_are_written_as_their_primitives() {
    let cat = TermCat;
    assert_eq!(cat.swap::<u8, u16>().to_string(), "exr △ exl");
    assert_eq!(cat.dup::<u8>().to_string(), "id △ id");
    assert_eq!(cat.cross(id(), id()).to_string(), "id ∘ exl △ id ∘ exr");
    assert_eq!(cat.jam::<u8>().to_string(), "id ▽ id");
    assert_eq!(cat.plus(id(), id()).to_string(), "inl ∘ id ▽ inr ∘ id");
}

#[test]
fn operators_bind_as_haskell_states() {
    let cat = TermCat;
    let pair = || cat.fork(Exl::<u8, u8>::exl(&cat), Exr::<u8, u8>::exr(&cat));
    let right_nested = cat.compose(pair(), cat.compose(pair(), pair()));
    assert_eq!(right_nested.to_string(), "(exl △ exr) ∘ (exl △ exr) ∘ (exl △ exr)");

    let swap = || cat.swap::<u8, u8>();
    let left_nested = cat.compose(cat.compose(swap(), swap()), swap());
    assert_eq!(left_nested.to_string(), "(exr △ exl) ∘ (exr △ exl) ∘ (exr △ exl)");
}

#[test]
fn closed_and_constant_terms_are_written_prefix() {
    let cat = TermCat;
    let paired = cat.fork(Exl::<u8, u8>::exl(&cat), cat.constant(1_u8));
    assert_eq!(cat.curry(paired).to_string(), "curry (exl △ const 1)");

    let curried = Curry::<u8, u16, u8>::curry(&cat, cat.exl());
    assert_eq!(cat.uncurry(curried).to_string(), "apply ∘ (curry exl ∘ exl △ exr)");
}

#[test]
fn a_written_term_reads_back() {
    let written = TermCat.swap::<u8, u16>().into_term();
    let document = serde_json::to_string(&written).expect("a term serializes");
    let read: Term = serde_json::from_str(&document).expect("and reads back");
    assert_eq!(read, written);
}

#[test]
fn derived_arithmetic_is_written_as_its_primitives() {
    let cat = TermCat;
    assert_eq!(cat.square::<f64>().to_string(), "mul ∘ (id △ id)");
    assert_eq!(cat.minimum::<f64>().to_string(), "if ∘ (less_or_equal △ id)");
}

#[test]
fn a_guarded_law_prints_its_precondition() {
    let cat = TermCat;
    let spelled = cat.compose(cat.mul(), cat.second::<f64, f64, f64>(cat.recip()));
    let nonzero = cat.compose(
        cat.not_equal(),
        cat.fork(Exr::<f64, f64>::exr(&cat), cat.compose(cat.zero(), Exr::<f64, f64>::exr(&cat))),
    );
    let law = cat.guarded(nonzero, cat.agree(cat.divide(), spelled));
    assert_eq!(
        law.to_string(),
        "or ∘ (not ∘ exl △ id ∘ exr) ∘ (not_equal ∘ (exr △ sub ∘ (id △ id) ∘ exr) △ equal ∘ (divide △ mul ∘ (exl △ recip ∘ exr)))"
    );
}

#[test]
fn feedback_and_delay_are_written_prefix() {
    let cat = TermCat;
    let running_sum = cat.feedback(0_i64, cat.fork(Num::<i64>::add(&cat), Num::<i64>::add(&cat)));
    assert_eq!(running_sum.to_string(), "feedback 0 (add △ add)");
    assert_eq!(cat.compose(running_sum, cat.delay(1_i64)).to_string(), "feedback 0 (add △ add) ∘ delay 1");
}
