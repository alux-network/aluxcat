use crate::MinMax;
use alux_ext::ext;
use aluxcat_category::{Cartesian, CartesianExt as _, Category, Compose, Fork, Identity};

/// Ring arithmetic on `A`, concat's `NumCat`.
pub trait Num<A>: Cartesian {
    /// `negate`.
    fn negate(&self) -> Self::Hom<A, A>;

    /// `a + b`.
    fn add(&self) -> Self::Hom<Self::Prod<A, A>, A>;

    /// `a - b`.
    fn sub(&self) -> Self::Hom<Self::Prod<A, A>, A>;

    /// `a * b`.
    fn mul(&self) -> Self::Hom<Self::Prod<A, A>, A>;
}

/// Division on `A`, concat's `FractionalCat`.
pub trait Fractional<A>: Num<A> {
    /// `recip`.
    fn recip(&self) -> Self::Hom<A, A>;

    /// `a / b`.
    fn divide(&self) -> Self::Hom<Self::Prod<A, A>, A>;
}

/// The elementary functions on `A`, concat's `FloatingCat`.
pub trait Floating<A>: Fractional<A> {
    /// `exp`.
    fn exp(&self) -> Self::Hom<A, A>;

    /// `log`, the natural logarithm.
    fn log(&self) -> Self::Hom<A, A>;

    /// `sqrt`.
    fn sqrt(&self) -> Self::Hom<A, A>;

    /// `sin`.
    fn sin(&self) -> Self::Hom<A, A>;

    /// `cos`.
    fn cos(&self) -> Self::Hom<A, A>;
}

/// The arithmetic every numeric category derives.
#[ext(name = NumExt)]
pub impl<This> This
where
    This: Category,
{
    /// `square`: `mul ∘ dup`.
    fn square<A>(&self) -> This::Hom<A, A>
    where
        This: Num<A> + Identity<A> + Fork<A, A, A> + Compose<A, <This as Cartesian>::Prod<A, A>, A>,
    {
        self.compose(self.mul(), self.dup())
    }

    /// `zero`: `sub ∘ dup`, so `a - a`. The ring's zero as a term, with no literal.
    fn zero<A>(&self) -> This::Hom<A, A>
    where
        This: Num<A> + Identity<A> + Fork<A, A, A> + Compose<A, <This as Cartesian>::Prod<A, A>, A>,
    {
        self.compose(self.sub(), self.dup())
    }

    /// `abs f`: `max ∘ (f △ negate ∘ f)`, the magnitude of what `f` answers.
    fn abs<X, A, P>(&self, f: This::Hom<X, A>) -> This::Hom<X, A>
    where
        This: Num<A> + MinMax<A> + Cartesian<Prod<A, A> = P> + Fork<X, A, A> + Compose<X, A, A> + Compose<X, P, A>,
        This::Hom<X, A>: Clone,
    {
        let negated = Compose::<X, A, A>::compose(self, self.negate(), f.clone());
        Compose::<X, P, A>::compose(self, self.max(), self.fork(f, negated))
    }
}
