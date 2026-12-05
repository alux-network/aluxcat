use crate::{Interval, IntervalCat};
use aluxcat_rep::{Alternatives, Fields};

impl<A, F> Fields<A, F> for IntervalCat {
    /// A struct is bounded by its fields' bounds, so taking it apart changes nothing.
    fn repr_fields(&self) -> Interval<A, F> {
        Interval::new(|bounds| bounds)
    }

    fn abst_fields(&self) -> Interval<F, A> {
        Interval::new(|bounds| bounds)
    }
}

impl<A, S> Alternatives<A, S> for IntervalCat {
    /// An enum is bounded by its alternatives' bounds.
    fn repr_alternative(&self) -> Interval<A, S> {
        Interval::new(|bounds| bounds)
    }

    fn abst_alternative(&self) -> Interval<S, A> {
        Interval::new(|bounds| bounds)
    }
}
