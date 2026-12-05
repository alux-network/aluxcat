use crate::{Change, Inc, IncCat, incremental::recomputed};
use aluxcat_fn::FnCat;
use aluxcat_num::{
    Boolean, Conditional, Convert, Equality, Floating, Fractional, Integral, Logic, MinMax, Num, Order, RealFrac, Truth,
};
use core::ops::{Add, Div, Mul, Neg, Sub};
use std::rc::Rc;

impl Boolean for IncCat {
    type Bool = bool;
}

impl Truth for IncCat {
    fn truth(&self, value: bool) -> bool {
        value
    }
}

impl Logic for IncCat {
    /// Negation flips exactly when its input flips.
    fn not(&self) -> Inc<bool, bool> {
        Inc::new(|b: bool| (!b, Rc::new(|db| db)))
    }

    fn and(&self) -> Inc<(bool, bool), bool> {
        recomputed(|(a, b): (bool, bool)| a && b)
    }

    fn or(&self) -> Inc<(bool, bool), bool> {
        recomputed(|(a, b): (bool, bool)| a || b)
    }

    /// `xor` flips when exactly one input flips.
    fn xor(&self) -> Inc<(bool, bool), bool> {
        Inc::new(|(a, b): (bool, bool)| (a ^ b, Rc::new(|(da, db): (bool, bool)| da ^ db)))
    }
}

impl<A> Conditional<A> for IncCat
where
    A: Change + 'static,
{
    fn if_then_else(&self) -> Inc<(bool, (A, A)), A> {
        recomputed(|(c, (a, b))| if c { a } else { b })
    }
}

impl<A> Equality<A> for IncCat
where
    A: Change + PartialEq + 'static,
{
    fn equal(&self) -> Inc<(A, A), bool> {
        recomputed(|(a, b): (A, A)| a == b)
    }

    fn not_equal(&self) -> Inc<(A, A), bool> {
        recomputed(|(a, b): (A, A)| a != b)
    }
}

impl<A> Order<A> for IncCat
where
    A: Change + PartialOrd + 'static,
{
    fn less_than(&self) -> Inc<(A, A), bool> {
        recomputed(|(a, b): (A, A)| a < b)
    }

    fn greater_than(&self) -> Inc<(A, A), bool> {
        recomputed(|(a, b): (A, A)| a > b)
    }

    fn less_or_equal(&self) -> Inc<(A, A), bool> {
        recomputed(|(a, b): (A, A)| a <= b)
    }

    fn greater_or_equal(&self) -> Inc<(A, A), bool> {
        recomputed(|(a, b): (A, A)| a >= b)
    }
}

impl<A> MinMax<A> for IncCat
where
    A: Change + PartialOrd + 'static,
{
    fn min(&self) -> Inc<(A, A), A> {
        recomputed(|(a, b): (A, A)| if a <= b { a } else { b })
    }

    fn max(&self) -> Inc<(A, A), A> {
        recomputed(|(a, b): (A, A)| if a >= b { a } else { b })
    }
}

impl<A> Num<A> for IncCat
where
    A: Change + Add<Output = A> + Sub<Output = A> + Mul<Output = A> + Neg<Output = A> + 'static,
{
    /// `Δ(-a) = -da`.
    fn negate(&self) -> Inc<A, A> {
        Inc::new(|a: A| (-a, Rc::new(|da: A| -da)))
    }

    /// `Δ(a + b) = da + db`.
    fn add(&self) -> Inc<(A, A), A> {
        Inc::new(|(a, b): (A, A)| (a + b, Rc::new(|(da, db): (A, A)| da + db)))
    }

    /// `Δ(a - b) = da - db`.
    fn sub(&self) -> Inc<(A, A), A> {
        Inc::new(|(a, b): (A, A)| (a - b, Rc::new(|(da, db): (A, A)| da - db)))
    }

    /// `Δ(a · b) = a·db + b·da + da·db`: exact, not the derivative.
    fn mul(&self) -> Inc<(A, A), A> {
        Inc::new(|(a, b): (A, A)| {
            let value = a.clone() * b.clone();
            (value, Rc::new(move |(da, db): (A, A)| a.clone() * db.clone() + b.clone() * da.clone() + da * db))
        })
    }
}

impl<A> Fractional<A> for IncCat
where
    A: Change + Add<Output = A> + Sub<Output = A> + Mul<Output = A> + Neg<Output = A> + Div<Output = A> + From<i8>,
    A: 'static,
{
    fn recip(&self) -> Inc<A, A> {
        recomputed(|a: A| A::from(1) / a)
    }

    fn divide(&self) -> Inc<(A, A), A> {
        recomputed(|(a, b): (A, A)| a / b)
    }
}

/// States `Floating` for a float type, each function recomputed at the changed input.
macro_rules! floating {
    ($($float:ty),+) => {$(
        impl Floating<$float> for IncCat {
            fn exp(&self) -> Inc<$float, $float> {
                recomputed(<$float>::exp)
            }

            fn log(&self) -> Inc<$float, $float> {
                recomputed(<$float>::ln)
            }

            fn sqrt(&self) -> Inc<$float, $float> {
                recomputed(<$float>::sqrt)
            }

            fn sin(&self) -> Inc<$float, $float> {
                recomputed(<$float>::sin)
            }

            fn cos(&self) -> Inc<$float, $float> {
                recomputed(<$float>::cos)
            }
        }
    )+};
}

floating!(f32, f64);

impl<A> Integral<A> for IncCat
where
    FnCat: Integral<A>,
    A: Change + Add<Output = A> + Sub<Output = A> + Mul<Output = A> + Neg<Output = A> + Clone + 'static,
{
    fn quot(&self) -> Inc<(A, A), A> {
        let f = Integral::<A>::quot(&FnCat);
        recomputed(move |p: (A, A)| f.call(p))
    }

    fn rem(&self) -> Inc<(A, A), A> {
        let f = Integral::<A>::rem(&FnCat);
        recomputed(move |p: (A, A)| f.call(p))
    }
}

impl<A> RealFrac<A> for IncCat
where
    FnCat: RealFrac<A>,
    IncCat: Fractional<A>,
    A: Change + 'static,
{
    fn floor(&self) -> Inc<A, A> {
        let f = RealFrac::<A>::floor(&FnCat);
        recomputed(move |a: A| f.call(a))
    }

    fn ceiling(&self) -> Inc<A, A> {
        let f = RealFrac::<A>::ceiling(&FnCat);
        recomputed(move |a: A| f.call(a))
    }

    fn truncate(&self) -> Inc<A, A> {
        let f = RealFrac::<A>::truncate(&FnCat);
        recomputed(move |a: A| f.call(a))
    }
}

impl<A, B> Convert<A, B> for IncCat
where
    FnCat: Convert<A, B>,
    A: Change + 'static,
    B: Change + 'static,
{
    fn convert(&self) -> Inc<A, B> {
        let f = Convert::<A, B>::convert(&FnCat);
        recomputed(move |a: A| f.call(a))
    }
}
