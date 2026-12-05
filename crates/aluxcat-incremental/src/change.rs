/// How a value changes: a change applies to an old value to give the new one, and two values have
/// the change between them. The change keeping a value `v` as it is is `between(v, v)`.
pub trait Change: Clone {
    /// The value after `change`.
    #[must_use]
    fn apply(self, change: Self) -> Self;

    /// The change taking `old` to `new`.
    #[must_use]
    fn between(old: Self, new: Self) -> Self;
}

/// States `Change` for a number type: a change is a difference.
macro_rules! difference {
    ($($ty:ty),+) => {$(
        impl Change for $ty {
            fn apply(self, change: Self) -> Self {
                self + change
            }

            fn between(old: Self, new: Self) -> Self {
                new - old
            }
        }
    )+};
}

difference!(i8, i16, i32, i64, i128, isize);
difference!(f32, f64);

/// A truth changes by flipping: its change is whether it flips.
impl Change for bool {
    fn apply(self, change: Self) -> Self {
        self ^ change
    }

    fn between(old: Self, new: Self) -> Self {
        old ^ new
    }
}

impl Change for () {
    fn apply(self, (): ()) {}

    fn between((): (), (): ()) {}
}

impl<A, B> Change for (A, B)
where
    A: Change,
    B: Change,
{
    fn apply(self, change: Self) -> Self {
        (self.0.apply(change.0), self.1.apply(change.1))
    }

    fn between(old: Self, new: Self) -> Self {
        (A::between(old.0, new.0), B::between(old.1, new.1))
    }
}

/// An array changes by its components' changes.
impl<A, const N: usize> Change for [A; N]
where
    A: Change,
{
    fn apply(self, change: Self) -> Self {
        let mut change = change.into_iter();
        self.map(|a| a.apply(change.next().expect("arrays of one length")))
    }

    fn between(old: Self, new: Self) -> Self {
        let mut new = new.into_iter();
        old.map(|a| A::between(a, new.next().expect("arrays of one length")))
    }
}
