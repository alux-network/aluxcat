use crate::{Ad, Diff};
use aluxcat_category::{Cartesian, Category, Compose, Exl, Exr, Fork};
use aluxcat_fn::FnCat;
use aluxcat_linear::{Jam, Scale, Zero};
use aluxcat_num::{
    Boolean, Conditional, Convert, Equality, Floating, Fractional, Integral, Logic, MinMax, Num, Order, RealFrac, Truth,
};
use core::ops::{Add, Div, Mul, Neg, Sub};

/// A primitive whose derivative is zero everywhere, as a comparison's or a connective's is.
fn flat<K, A, B>(k: &K, f: impl Fn(A) -> B + 'static) -> Diff<A, B, K::Hom<A, B>>
where
    K: Zero<A, B> + Clone + 'static,
{
    let k = k.clone();
    Diff::new(move |a| (f(a), k.zero()))
}

/// The linear map `(da, db) ↦ s·da + t·db`: the derivative of a primitive of two arguments.
fn jam_scaled<K, A>(k: &K, s: A, t: A) -> K::Hom<(A, A), A>
where
    K: Jam<A> + Scale<A> + Exl<A, A> + Exr<A, A> + Cartesian<Prod<A, A> = (A, A)>,
    K: Fork<(A, A), A, A> + Compose<(A, A), A, A> + Compose<(A, A), (A, A), A>,
{
    let left = k.compose(k.scale(s), k.exl());
    let right = k.compose(k.scale(t), k.exr());
    k.compose(k.jam(), k.fork(left, right))
}

impl<K> Boolean for Ad<K>
where
    K: Category,
{
    type Bool = bool;
}

impl<K> Truth for Ad<K>
where
    K: Category,
{
    fn truth(&self, value: bool) -> bool {
        value
    }
}

impl<K> Logic for Ad<K>
where
    K: Zero<bool, bool> + Zero<(bool, bool), bool> + Clone + 'static,
{
    fn not(&self) -> Diff<bool, bool, K::Hom<bool, bool>> {
        flat(&self.0, |b: bool| !b)
    }

    fn and(&self) -> Diff<(bool, bool), bool, K::Hom<(bool, bool), bool>> {
        flat(&self.0, |(a, b): (bool, bool)| a && b)
    }

    fn or(&self) -> Diff<(bool, bool), bool, K::Hom<(bool, bool), bool>> {
        flat(&self.0, |(a, b): (bool, bool)| a || b)
    }

    fn xor(&self) -> Diff<(bool, bool), bool, K::Hom<(bool, bool), bool>> {
        flat(&self.0, |(a, b): (bool, bool)| a ^ b)
    }
}

impl<K, A> Conditional<A> for Ad<K>
where
    K: Exl<A, A> + Exr<A, A> + Exr<bool, (A, A)> + Compose<(bool, (A, A)), (A, A), A> + Clone + 'static,
    K: Cartesian<Prod<A, A> = (A, A)> + Cartesian<Prod<bool, (A, A)> = (bool, (A, A))>,
    A: 'static,
{
    /// The derivative of the alternative chosen: piecewise, as the choice is.
    fn if_then_else(&self) -> Diff<(bool, (A, A)), A, K::Hom<(bool, (A, A)), A>> {
        let k = self.0.clone();
        Diff::new(move |(c, (a, b))| {
            let alternatives = Exr::<bool, (A, A)>::exr(&k);
            if c {
                (a, k.compose(Exl::<A, A>::exl(&k), alternatives))
            } else {
                (b, k.compose(Exr::<A, A>::exr(&k), alternatives))
            }
        })
    }
}

impl<K, A> Equality<A> for Ad<K>
where
    K: Zero<(A, A), bool> + Clone + 'static,
    A: PartialEq + 'static,
{
    fn equal(&self) -> Diff<(A, A), bool, K::Hom<(A, A), bool>> {
        flat(&self.0, |(a, b): (A, A)| a == b)
    }

    fn not_equal(&self) -> Diff<(A, A), bool, K::Hom<(A, A), bool>> {
        flat(&self.0, |(a, b): (A, A)| a != b)
    }
}

impl<K, A> Order<A> for Ad<K>
where
    K: Zero<(A, A), bool> + Clone + 'static,
    A: PartialOrd + 'static,
{
    fn less_than(&self) -> Diff<(A, A), bool, K::Hom<(A, A), bool>> {
        flat(&self.0, |(a, b): (A, A)| a < b)
    }

    fn greater_than(&self) -> Diff<(A, A), bool, K::Hom<(A, A), bool>> {
        flat(&self.0, |(a, b): (A, A)| a > b)
    }

    fn less_or_equal(&self) -> Diff<(A, A), bool, K::Hom<(A, A), bool>> {
        flat(&self.0, |(a, b): (A, A)| a <= b)
    }

    fn greater_or_equal(&self) -> Diff<(A, A), bool, K::Hom<(A, A), bool>> {
        flat(&self.0, |(a, b): (A, A)| a >= b)
    }
}

impl<K, A> Num<A> for Ad<K>
where
    K: Jam<A> + Scale<A> + Exl<A, A> + Exr<A, A> + Cartesian<Prod<A, A> = (A, A)> + Clone + 'static,
    K: Fork<(A, A), A, A> + Compose<(A, A), A, A> + Compose<(A, A), (A, A), A>,
    A: Add<Output = A> + Sub<Output = A> + Mul<Output = A> + Neg<Output = A> + From<i8> + Clone + 'static,
{
    /// `d(-a) = -da`.
    fn negate(&self) -> Diff<A, A, K::Hom<A, A>> {
        let k = self.0.clone();
        Diff::new(move |a: A| (-a, k.scale(A::from(-1))))
    }

    /// `d(a + b) = da + db`.
    fn add(&self) -> Diff<(A, A), A, K::Hom<(A, A), A>> {
        let k = self.0.clone();
        Diff::new(move |(a, b): (A, A)| (a + b, k.jam()))
    }

    /// `d(a - b) = da - db`.
    fn sub(&self) -> Diff<(A, A), A, K::Hom<(A, A), A>> {
        let k = self.0.clone();
        Diff::new(move |(a, b): (A, A)| (a - b, jam_scaled(&k, A::from(1), A::from(-1))))
    }

    /// `d(a · b) = b·da + a·db`.
    fn mul(&self) -> Diff<(A, A), A, K::Hom<(A, A), A>> {
        let k = self.0.clone();
        Diff::new(move |(a, b): (A, A)| (a.clone() * b.clone(), jam_scaled(&k, b, a)))
    }
}

impl<K, A> Fractional<A> for Ad<K>
where
    K: Jam<A> + Scale<A> + Exl<A, A> + Exr<A, A> + Cartesian<Prod<A, A> = (A, A)> + Clone + 'static,
    K: Fork<(A, A), A, A> + Compose<(A, A), A, A> + Compose<(A, A), (A, A), A>,
    A: Add<Output = A> + Sub<Output = A> + Mul<Output = A> + Neg<Output = A> + Div<Output = A> + From<i8> + Clone,
    A: 'static,
{
    /// `d(1/a) = -da/a²`.
    fn recip(&self) -> Diff<A, A, K::Hom<A, A>> {
        let k = self.0.clone();
        Diff::new(move |a: A| {
            let r = A::from(1) / a;
            (r.clone(), k.scale(-(r.clone() * r)))
        })
    }

    /// `d(a/b) = da/b - a·db/b²`.
    fn divide(&self) -> Diff<(A, A), A, K::Hom<(A, A), A>> {
        let k = self.0.clone();
        Diff::new(move |(a, b): (A, A)| {
            let r = A::from(1) / b;
            let q = a * r.clone();
            (q.clone(), jam_scaled(&k, r.clone(), -(q * r)))
        })
    }
}

/// States `Floating` for a float type: each elementary function with its derivative.
macro_rules! floating {
    ($($float:ty),+) => {$(
        impl<K> Floating<$float> for Ad<K>
        where
            K: Jam<$float> + Scale<$float> + Exl<$float, $float> + Exr<$float, $float> + Clone + 'static,
            K: Cartesian<Prod<$float, $float> = ($float, $float)> + Fork<($float, $float), $float, $float>,
            K: Compose<($float, $float), $float, $float> + Compose<($float, $float), ($float, $float), $float>,
        {
            /// `d(eᵃ) = eᵃ·da`.
            fn exp(&self) -> Diff<$float, $float, K::Hom<$float, $float>> {
                let k = self.0.clone();
                Diff::new(move |a: $float| (a.exp(), k.scale(a.exp())))
            }

            /// `d(ln a) = da/a`.
            fn log(&self) -> Diff<$float, $float, K::Hom<$float, $float>> {
                let k = self.0.clone();
                Diff::new(move |a: $float| (a.ln(), k.scale(a.recip())))
            }

            /// `d(√a) = da/(2√a)`.
            fn sqrt(&self) -> Diff<$float, $float, K::Hom<$float, $float>> {
                let k = self.0.clone();
                Diff::new(move |a: $float| (a.sqrt(), k.scale((2.0 * a.sqrt()).recip())))
            }

            /// `d(sin a) = cos a·da`.
            fn sin(&self) -> Diff<$float, $float, K::Hom<$float, $float>> {
                let k = self.0.clone();
                Diff::new(move |a: $float| (a.sin(), k.scale(a.cos())))
            }

            /// `d(cos a) = -sin a·da`.
            fn cos(&self) -> Diff<$float, $float, K::Hom<$float, $float>> {
                let k = self.0.clone();
                Diff::new(move |a: $float| (a.cos(), k.scale(-a.sin())))
            }
        }
    )+};
}

floating!(f32, f64);

impl<K, A> MinMax<A> for Ad<K>
where
    K: Exl<A, A> + Exr<A, A> + Cartesian<Prod<A, A> = (A, A)> + Clone + 'static,
    A: PartialOrd + 'static,
{
    /// The derivative of the argument chosen: `exl` or `exr`.
    fn min(&self) -> Diff<(A, A), A, K::Hom<(A, A), A>> {
        let k = self.0.clone();
        Diff::new(move |(a, b): (A, A)| if a <= b { (a, k.exl()) } else { (b, k.exr()) })
    }

    /// The derivative of the argument chosen: `exl` or `exr`.
    fn max(&self) -> Diff<(A, A), A, K::Hom<(A, A), A>> {
        let k = self.0.clone();
        Diff::new(move |(a, b): (A, A)| if a >= b { (a, k.exl()) } else { (b, k.exr()) })
    }
}

/// States `RealFrac` for a float type: rounding is a step function, flat wherever it is differentiable.
macro_rules! real_frac {
    ($($float:ty),+) => {$(
        impl<K> RealFrac<$float> for Ad<K>
        where
            K: Jam<$float> + Scale<$float> + Exl<$float, $float> + Exr<$float, $float> + Zero<$float, $float>,
            K: Cartesian<Prod<$float, $float> = ($float, $float)> + Fork<($float, $float), $float, $float>,
            K: Compose<($float, $float), $float, $float> + Compose<($float, $float), ($float, $float), $float>,
            K: Clone + 'static,
        {
            fn floor(&self) -> Diff<$float, $float, K::Hom<$float, $float>> {
                flat(&self.0, <$float>::floor)
            }

            fn ceiling(&self) -> Diff<$float, $float, K::Hom<$float, $float>> {
                flat(&self.0, <$float>::ceil)
            }

            fn truncate(&self) -> Diff<$float, $float, K::Hom<$float, $float>> {
                flat(&self.0, <$float>::trunc)
            }
        }
    )+};
}

real_frac!(f32, f64);

/// States `Integral` for an integer type: integers vary in steps, so `quot` and `rem` are flat
/// wherever they are differentiable.
macro_rules! integral {
    ($($int:ty),+) => {$(
        impl<K> Integral<$int> for Ad<K>
        where
            K: Jam<$int> + Scale<$int> + Exl<$int, $int> + Exr<$int, $int> + Zero<($int, $int), $int>,
            K: Cartesian<Prod<$int, $int> = ($int, $int)> + Fork<($int, $int), $int, $int>,
            K: Compose<($int, $int), $int, $int> + Compose<($int, $int), ($int, $int), $int>,
            K: Clone + 'static,
        {
            fn quot(&self) -> Diff<($int, $int), $int, K::Hom<($int, $int), $int>> {
                flat(&self.0, |(a, b): ($int, $int)| a / b)
            }

            fn rem(&self) -> Diff<($int, $int), $int, K::Hom<($int, $int), $int>> {
                flat(&self.0, |(a, b): ($int, $int)| a % b)
            }
        }
    )+};
}

integral!(i32, i64);

/// States `Convert` between an integer type and another number type: flat, since one side varies in steps.
macro_rules! convert {
    ($($from:ty),+; $to:tt) => {$(convert!(@one $from; $to);)+};
    (@one $from:ty; [$($to:ty),+]) => {$(
        impl<K> Convert<$from, $to> for Ad<K>
        where
            K: Zero<$from, $to> + Clone + 'static,
        {
            fn convert(&self) -> Diff<$from, $to, K::Hom<$from, $to>> {
                let convert = Convert::<$from, $to>::convert(&FnCat);
                flat(&self.0, move |a| convert.call(a))
            }
        }
    )+};
}

convert!(i32, i64, u32, u64, usize; [i32, i64, u32, u64, usize, f32, f64]);
convert!(f32, f64; [i32, i64, u32, u64, usize]);
