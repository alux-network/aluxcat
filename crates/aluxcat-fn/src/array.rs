use crate::{Additive, FnCat, Function};
use aluxcat_array::{Indexed, Project, Tabulate};

impl Indexed for FnCat {
    type Arr<A, const N: usize> = [A; N];
}

impl<A, const N: usize> Project<A, N> for FnCat
where
    A: 'static,
{
    fn project(&self, index: usize) -> Function<[A; N], A> {
        Function::new(move |xs: [A; N]| xs.into_iter().nth(index).expect("an index below the array's length"))
    }
}

impl<A, B, const N: usize> Tabulate<A, B, N> for FnCat
where
    A: Clone + 'static,
    B: 'static,
{
    fn tabulate(&self, fs: [Function<A, B>; N]) -> Function<A, [B; N]> {
        Function::new(move |a: A| fs.each_ref().map(|f| f.call(a.clone())))
    }
}

/// An array sums by its components.
impl<A, const N: usize> Additive for [A; N]
where
    A: Additive,
{
    fn zero() -> Self {
        core::array::from_fn(|_| A::zero())
    }

    fn is_zero(&self) -> bool {
        self.iter().all(Additive::is_zero)
    }

    fn plus(self, other: Self) -> Self {
        let mut other = other.into_iter();
        self.map(|a| a.plus(other.next().expect("arrays of one length")))
    }
}
