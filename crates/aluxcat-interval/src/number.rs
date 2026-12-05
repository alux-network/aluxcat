use crate::{Interval, IntervalCat, Iv};
use aluxcat_num::{
    Boolean, Conditional, Convert, Equality, Floating, Fractional, Integral, Logic, MinMax, Num, Order, RealFrac, Truth,
};
use core::f64::consts::{FRAC_PI_2, PI};

fn range(bounds: &Iv) -> (f64, f64) {
    match bounds {
        Iv::Range(lo, hi) => (*lo, *hi),
        other => unreachable!("a number is bounded by a range, not {other:?}"),
    }
}

fn truths(bounds: &Iv) -> (bool, bool) {
    match bounds {
        Iv::Truth { may_true, may_false } => (*may_true, *may_false),
        other => unreachable!("a truth is bounded by its possible truths, not {other:?}"),
    }
}

fn ranges(bounds: Iv) -> ((f64, f64), (f64, f64)) {
    let Iv::Pair(a, b) = bounds else { unreachable!("a pair is bounded by a pair") };
    (range(&a), range(&b))
}

fn unary<A, B>(f: impl Fn(f64, f64) -> (f64, f64) + 'static) -> Interval<A, B> {
    Interval::new(move |bounds| {
        let (lo, hi) = range(&bounds);
        let (a, b) = f(lo, hi);
        Iv::range(a, b)
    })
}

fn binary<A>(f: impl Fn((f64, f64), (f64, f64)) -> (f64, f64) + 'static) -> Interval<(A, A), A> {
    Interval::new(move |bounds| {
        let (x, y) = ranges(bounds);
        let (a, b) = f(x, y);
        Iv::range(a, b)
    })
}

fn compare<A>(test: impl Fn((f64, f64), (f64, f64)) -> (bool, bool) + 'static) -> Interval<(A, A), bool> {
    Interval::new(move |bounds| {
        let (x, y) = ranges(bounds);
        let (may_true, may_false) = test(x, y);
        Iv::Truth { may_true, may_false }
    })
}

fn connective(f: impl Fn((bool, bool), (bool, bool)) -> (bool, bool) + 'static) -> Interval<(bool, bool), bool> {
    Interval::new(move |bounds| {
        let Iv::Pair(a, b) = bounds else { unreachable!("a pair is bounded by a pair") };
        let (may_true, may_false) = f(truths(&a), truths(&b));
        Iv::Truth { may_true, may_false }
    })
}

/// The least and greatest of `values`.
fn extent(values: &[f64]) -> (f64, f64) {
    values.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &v| (lo.min(v), hi.max(v)))
}

/// The bounds of `f` over `[lo, hi]`, where `f` peaks at `phase + 2πk` and dips at `phase + π + 2πk`.
fn periodic(lo: f64, hi: f64, f: fn(f64) -> f64, phase: f64) -> (f64, f64) {
    if hi - lo >= 2.0 * PI {
        return (-1.0, 1.0);
    }
    let (mut least, mut most) = extent(&[f(lo), f(hi)]);
    let first = ((lo - phase) / PI).ceil();
    let mut k = first;
    while phase + k * PI <= hi {
        #[allow(clippy::cast_possible_truncation)]
        if (k as i64).rem_euclid(2) == 0 {
            most = 1.0;
        } else {
            least = -1.0;
        }
        k += 1.0;
    }
    (least, most)
}

impl Boolean for IntervalCat {
    type Bool = bool;
}

impl Truth for IntervalCat {
    fn truth(&self, value: bool) -> bool {
        value
    }
}

impl Logic for IntervalCat {
    fn not(&self) -> Interval<bool, bool> {
        Interval::new(|bounds| {
            let (may_true, may_false) = truths(&bounds);
            Iv::Truth { may_true: may_false, may_false: may_true }
        })
    }

    fn and(&self) -> Interval<(bool, bool), bool> {
        connective(|(t1, f1), (t2, f2)| (t1 && t2, f1 || f2))
    }

    fn or(&self) -> Interval<(bool, bool), bool> {
        connective(|(t1, f1), (t2, f2)| (t1 || t2, f1 && f2))
    }

    fn xor(&self) -> Interval<(bool, bool), bool> {
        connective(|(t1, f1), (t2, f2)| ((t1 && f2) || (f1 && t2), (t1 && t2) || (f1 && f2)))
    }
}

impl<A> Conditional<A> for IntervalCat {
    /// The alternative a certain condition chooses, or the hull of both for an uncertain one.
    fn if_then_else(&self) -> Interval<(bool, (A, A)), A> {
        Interval::new(|bounds| {
            let Iv::Pair(c, alternatives) = bounds else { unreachable!("a pair is bounded by a pair") };
            let Iv::Pair(then, otherwise) = *alternatives else { unreachable!("a pair is bounded by a pair") };
            match truths(&c) {
                (true, false) => *then,
                (false, true) => *otherwise,
                _ => then.hull(*otherwise),
            }
        })
    }
}

/// Equality is certain only between two single, equal points, which is an exact comparison.
#[allow(clippy::float_cmp)]
impl<A> Equality<A> for IntervalCat {
    fn equal(&self) -> Interval<(A, A), bool> {
        compare(|(a, b), (c, d)| (a <= d && c <= b, !(a == b && c == d && a == c)))
    }

    fn not_equal(&self) -> Interval<(A, A), bool> {
        compare(|(a, b), (c, d)| (!(a == b && c == d && a == c), a <= d && c <= b))
    }
}

impl<A> Order<A> for IntervalCat {
    fn less_than(&self) -> Interval<(A, A), bool> {
        compare(|(a, b), (c, d)| (a < d, b >= c))
    }

    fn greater_than(&self) -> Interval<(A, A), bool> {
        compare(|(a, b), (c, d)| (b > c, a <= d))
    }

    fn less_or_equal(&self) -> Interval<(A, A), bool> {
        compare(|(a, b), (c, d)| (a <= d, b > c))
    }

    fn greater_or_equal(&self) -> Interval<(A, A), bool> {
        compare(|(a, b), (c, d)| (b >= c, a < d))
    }
}

impl Fractional<f64> for IntervalCat {
    /// Unbounded where the range holds zero.
    fn recip(&self) -> Interval<f64, f64> {
        unary(|lo, hi| if lo <= 0.0 && 0.0 <= hi { (f64::NEG_INFINITY, f64::INFINITY) } else { (1.0 / hi, 1.0 / lo) })
    }

    fn divide(&self) -> Interval<(f64, f64), f64> {
        binary(|(a, b), (c, d)| {
            if c <= 0.0 && 0.0 <= d {
                (f64::NEG_INFINITY, f64::INFINITY)
            } else {
                extent(&[a / c, a / d, b / c, b / d])
            }
        })
    }
}

impl Floating<f64> for IntervalCat {
    fn exp(&self) -> Interval<f64, f64> {
        unary(|lo, hi| (lo.exp(), hi.exp()))
    }

    fn log(&self) -> Interval<f64, f64> {
        unary(|lo, hi| (lo.ln(), hi.ln()))
    }

    fn sqrt(&self) -> Interval<f64, f64> {
        unary(|lo, hi| (lo.sqrt(), hi.sqrt()))
    }

    fn sin(&self) -> Interval<f64, f64> {
        unary(|lo, hi| periodic(lo, hi, f64::sin, FRAC_PI_2))
    }

    fn cos(&self) -> Interval<f64, f64> {
        unary(|lo, hi| periodic(lo, hi, f64::cos, 0.0))
    }
}

impl RealFrac<f64> for IntervalCat {
    /// Monotone: the bounds rounded down.
    fn floor(&self) -> Interval<f64, f64> {
        unary(|lo, hi| (lo.floor(), hi.floor()))
    }

    /// Monotone: the bounds rounded up.
    fn ceiling(&self) -> Interval<f64, f64> {
        unary(|lo, hi| (lo.ceil(), hi.ceil()))
    }

    /// Monotone: the bounds rounded toward zero.
    fn truncate(&self) -> Interval<f64, f64> {
        unary(|lo, hi| (lo.trunc(), hi.trunc()))
    }
}

/// States `Num` and `MinMax` for a number type. Integers are bounded exactly while they do not overflow.
macro_rules! number {
    ($($ty:ty),+) => {$(
        impl Num<$ty> for IntervalCat {
            fn negate(&self) -> Interval<$ty, $ty> {
                unary(|lo, hi| (-hi, -lo))
            }

            fn add(&self) -> Interval<($ty, $ty), $ty> {
                binary(|(a, b), (c, d)| (a + c, b + d))
            }

            fn sub(&self) -> Interval<($ty, $ty), $ty> {
                binary(|(a, b), (c, d)| (a - d, b - c))
            }

            fn mul(&self) -> Interval<($ty, $ty), $ty> {
                binary(|(a, b), (c, d)| extent(&[a * c, a * d, b * c, b * d]))
            }
        }

        impl MinMax<$ty> for IntervalCat {
            /// Monotone in both arguments: the least of the lower ends to the least of the upper ends.
            fn min(&self) -> Interval<($ty, $ty), $ty> {
                binary(|(a, b), (c, d)| (a.min(c), b.min(d)))
            }

            /// Monotone in both arguments: the greatest of the lower ends to the greatest of the upper ends.
            fn max(&self) -> Interval<($ty, $ty), $ty> {
                binary(|(a, b), (c, d)| (a.max(c), b.max(d)))
            }
        }
    )+};
}

number!(f64, i32, i64, u32, u64, usize);

/// The bounds of `x / y` truncated, for `y` in `[c, d]` not holding zero.
fn quotients((a, b): (f64, f64), (c, d): (f64, f64)) -> (f64, f64) {
    let (lo, hi) = extent(&[a / c, a / d, b / c, b / d]);
    (lo.trunc(), hi.trunc())
}

/// States `Integral` for an integer type.
macro_rules! integral {
    ($($ty:ty),+) => {$(
        impl Integral<$ty> for IntervalCat {
            /// Monotone in the dividend on each side of zero: the quotients at the corners, truncated. A
            /// divisor range holding zero is split at it, since an integer divisor is never zero.
            fn quot(&self) -> Interval<($ty, $ty), $ty> {
                binary(|x, (c, d)| {
                    let below = (c <= -1.0).then(|| quotients(x, (c, d.min(-1.0))));
                    let above = (d >= 1.0).then(|| quotients(x, (c.max(1.0), d)));
                    match (below, above) {
                        (Some((a, b)), Some((e, f))) => (a.min(e), b.max(f)),
                        (Some(one), None) | (None, Some(one)) => one,
                        (None, None) => (f64::NEG_INFINITY, f64::INFINITY),
                    }
                })
            }

            /// Smaller in magnitude than the divisor and signed as the dividend.
            fn rem(&self) -> Interval<($ty, $ty), $ty> {
                binary(|(a, b), (c, d)| {
                    let most = c.abs().max(d.abs()) - 1.0;
                    (a.max(-most).min(0.0), b.min(most).max(0.0))
                })
            }
        }
    )+};
}

integral!(i32, i64, u32, u64, usize);

/// States `Convert` to an integer type, as `as` does: the bounds truncated, or the whole target range
/// where they leave it, since `as` saturates or wraps there.
macro_rules! to_integer {
    ($($from:ty),+; $to:tt) => {$(to_integer!(@one $from; $to);)+};
    (@one $from:ty; [$($to:ty),+]) => {$(
        impl Convert<$from, $to> for IntervalCat {
            #[allow(clippy::cast_precision_loss, clippy::cast_lossless)]
            fn convert(&self) -> Interval<$from, $to> {
                unary(|lo, hi| {
                    let (min, max) = (<$to>::MIN as f64, <$to>::MAX as f64);
                    let (lo, hi) = (lo.trunc(), hi.trunc());
                    if lo < min || hi > max { (min, max) } else { (lo, hi) }
                })
            }
        }
    )+};
}

to_integer!(i32, i64, u32, u64, usize, f32, f64; [i32, i64, u32, u64, usize]);

/// States `Convert` to a float type: the same bounds.
macro_rules! to_float {
    ($($from:ty),+; $to:tt) => {$(to_float!(@one $from; $to);)+};
    (@one $from:ty; [$($to:ty),+]) => {$(
        impl Convert<$from, $to> for IntervalCat {
            fn convert(&self) -> Interval<$from, $to> {
                unary(|lo, hi| (lo, hi))
            }
        }
    )+};
}

to_float!(i32, i64, u32, u64, usize, f32, f64; [f32, f64]);
