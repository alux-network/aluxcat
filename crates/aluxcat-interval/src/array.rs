use crate::{Interval, IntervalCat, Iv};
use aluxcat_array::{Indexed, Project, Tabulate};

impl Indexed for IntervalCat {
    type Arr<A, const N: usize> = [A; N];
}

impl<A, const N: usize> Project<A, N> for IntervalCat {
    fn project(&self, index: usize) -> Interval<[A; N], A> {
        Interval::new(move |bounds| match bounds {
            Iv::Array(mut components) => components.swap_remove(index),
            other => unreachable!("an array is bounded by an array, not {other:?}"),
        })
    }
}

impl<A, B, const N: usize> Tabulate<A, B, N> for IntervalCat {
    /// Each component's bounds, separately.
    fn tabulate(&self, fs: [Interval<A, B>; N]) -> Interval<A, [B; N]> {
        let fs: Vec<_> = fs.into_iter().map(|f| f.bounds).collect();
        Interval::new(move |bounds: Iv| Iv::Array(fs.iter().map(|f| f(bounds.clone())).collect()))
    }
}
