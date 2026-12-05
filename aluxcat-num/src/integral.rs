use crate::{Fractional, Num};
use aluxcat_category::Category;

/// Integer division on `A`, concat's `IntegralCat`: `quot` and `rem` truncate toward zero, as Rust's `/` and `%`
/// do on integers.
pub trait Integral<A>: Num<A> {
    /// `a / b`, truncated toward zero.
    fn quot(&self) -> Self::Hom<Self::Prod<A, A>, A>;

    /// `a % b`, the remainder of `quot`, with the sign of `a`.
    fn rem(&self) -> Self::Hom<Self::Prod<A, A>, A>;
}

/// Rounding to a whole value of `A`, concat's `RealFracCat`.
pub trait RealFrac<A>: Fractional<A> {
    /// `floor`.
    fn floor(&self) -> Self::Hom<A, A>;

    /// `ceil`.
    fn ceiling(&self) -> Self::Hom<A, A>;

    /// `trunc`.
    fn truncate(&self) -> Self::Hom<A, A>;
}

/// A number of `A` as the nearest `B`, concat's `FromIntegralCat`, and Rust's `as` between numbers in general.
pub trait Convert<A, B>: Category {
    /// `a as B`.
    fn convert(&self) -> Self::Hom<A, B>;
}
