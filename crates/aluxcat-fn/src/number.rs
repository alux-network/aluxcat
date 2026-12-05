use crate::{FnCat, Function};
use aluxcat_num::{
    Boolean, Conditional, Convert, Equality, Floating, Fractional, Integral, Logic, MinMax, Num, Order, RealFrac, Truth,
};
use core::ops::{Add, Div, Mul, Neg, Rem, Sub};

impl Boolean for FnCat {
    type Bool = bool;
}

impl Truth for FnCat {
    fn truth(&self, value: bool) -> bool {
        value
    }
}

impl Logic for FnCat {
    fn not(&self) -> Function<bool, bool> {
        Function::new(|b: bool| !b)
    }

    fn and(&self) -> Function<(bool, bool), bool> {
        Function::new(|(a, b)| a && b)
    }

    fn or(&self) -> Function<(bool, bool), bool> {
        Function::new(|(a, b)| a || b)
    }

    fn xor(&self) -> Function<(bool, bool), bool> {
        Function::new(|(a, b): (bool, bool)| a ^ b)
    }
}

impl<A> Conditional<A> for FnCat
where
    A: 'static,
{
    fn if_then_else(&self) -> Function<(bool, (A, A)), A> {
        Function::new(|(c, (a, b))| if c { a } else { b })
    }
}

impl<A> Equality<A> for FnCat
where
    A: PartialEq + 'static,
{
    fn equal(&self) -> Function<(A, A), bool> {
        Function::new(|(a, b)| a == b)
    }

    fn not_equal(&self) -> Function<(A, A), bool> {
        Function::new(|(a, b)| a != b)
    }
}

impl<A> Order<A> for FnCat
where
    A: PartialOrd + 'static,
{
    fn less_than(&self) -> Function<(A, A), bool> {
        Function::new(|(a, b)| a < b)
    }

    fn greater_than(&self) -> Function<(A, A), bool> {
        Function::new(|(a, b)| a > b)
    }

    fn less_or_equal(&self) -> Function<(A, A), bool> {
        Function::new(|(a, b)| a <= b)
    }

    fn greater_or_equal(&self) -> Function<(A, A), bool> {
        Function::new(|(a, b)| a >= b)
    }
}

impl<A> Num<A> for FnCat
where
    A: Add<Output = A> + Sub<Output = A> + Mul<Output = A> + Neg<Output = A> + 'static,
{
    fn negate(&self) -> Function<A, A> {
        Function::new(|a: A| -a)
    }

    fn add(&self) -> Function<(A, A), A> {
        Function::new(|(a, b): (A, A)| a + b)
    }

    fn sub(&self) -> Function<(A, A), A> {
        Function::new(|(a, b): (A, A)| a - b)
    }

    fn mul(&self) -> Function<(A, A), A> {
        Function::new(|(a, b): (A, A)| a * b)
    }
}

impl<A> Fractional<A> for FnCat
where
    A: Add<Output = A> + Sub<Output = A> + Mul<Output = A> + Neg<Output = A> + Div<Output = A> + From<u8> + 'static,
{
    fn recip(&self) -> Function<A, A> {
        Function::new(|a: A| A::from(1) / a)
    }

    fn divide(&self) -> Function<(A, A), A> {
        Function::new(|(a, b): (A, A)| a / b)
    }
}

/// States `Floating` for a float type through its inherent functions.
macro_rules! floating {
    ($($float:ty),+) => {$(
        impl Floating<$float> for FnCat {
            fn exp(&self) -> Function<$float, $float> {
                Function::new(<$float>::exp)
            }

            fn log(&self) -> Function<$float, $float> {
                Function::new(<$float>::ln)
            }

            fn sqrt(&self) -> Function<$float, $float> {
                Function::new(<$float>::sqrt)
            }

            fn sin(&self) -> Function<$float, $float> {
                Function::new(<$float>::sin)
            }

            fn cos(&self) -> Function<$float, $float> {
                Function::new(<$float>::cos)
            }
        }
    )+};
}

floating!(f32, f64);

impl<A> MinMax<A> for FnCat
where
    A: PartialOrd + 'static,
{
    fn min(&self) -> Function<(A, A), A> {
        Function::new(|(a, b): (A, A)| if a <= b { a } else { b })
    }

    fn max(&self) -> Function<(A, A), A> {
        Function::new(|(a, b): (A, A)| if a >= b { a } else { b })
    }
}

impl<A> Integral<A> for FnCat
where
    A: Add<Output = A> + Sub<Output = A> + Mul<Output = A> + Neg<Output = A> + Div<Output = A> + Rem<Output = A>,
    A: 'static,
{
    fn quot(&self) -> Function<(A, A), A> {
        Function::new(|(a, b): (A, A)| a / b)
    }

    fn rem(&self) -> Function<(A, A), A> {
        Function::new(|(a, b): (A, A)| a % b)
    }
}

/// States `RealFrac` for a float type through its inherent functions.
macro_rules! real_frac {
    ($($float:ty),+) => {$(
        impl RealFrac<$float> for FnCat {
            fn floor(&self) -> Function<$float, $float> {
                Function::new(<$float>::floor)
            }

            fn ceiling(&self) -> Function<$float, $float> {
                Function::new(<$float>::ceil)
            }

            fn truncate(&self) -> Function<$float, $float> {
                Function::new(<$float>::trunc)
            }
        }
    )+};
}

real_frac!(f32, f64);

/// States `Convert` from each number type to each, as `as` does.
macro_rules! convert {
    ($($from:ty),+; $to:tt) => {$(convert!(@one $from; $to);)+};
    (@one $from:ty; [$($to:ty),+]) => {$(
        impl Convert<$from, $to> for FnCat {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]
            #[allow(clippy::cast_lossless, clippy::cast_possible_wrap, clippy::unnecessary_cast)]
            fn convert(&self) -> Function<$from, $to> {
                Function::new(|a: $from| a as $to)
            }
        }
    )+};
}

convert!(i32, i64, u32, u64, usize, f32, f64; [i32, i64, u32, u64, usize, f32, f64]);
