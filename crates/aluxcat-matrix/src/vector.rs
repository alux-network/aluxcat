/// A value laid out as a vector of `f64` scalars, the objects of [`MatrixCat`](crate::MatrixCat).
pub trait Vector {
    /// How many scalars the value holds.
    const DIM: usize;

    /// Appends the value's scalars to `out`, in order.
    fn flatten(&self, out: &mut Vec<f64>);

    /// The value whose scalars start `scalars`, and the scalars after it.
    fn unflatten(scalars: &[f64]) -> (Self, &[f64])
    where
        Self: Sized;
}

impl Vector for f64 {
    const DIM: usize = 1;

    fn flatten(&self, out: &mut Vec<f64>) {
        out.push(*self);
    }

    fn unflatten(scalars: &[f64]) -> (Self, &[f64]) {
        (scalars[0], &scalars[1..])
    }
}

impl Vector for () {
    const DIM: usize = 0;

    fn flatten(&self, _: &mut Vec<f64>) {}

    fn unflatten(scalars: &[f64]) -> (Self, &[f64]) {
        ((), scalars)
    }
}

impl<A, B> Vector for (A, B)
where
    A: Vector,
    B: Vector,
{
    const DIM: usize = A::DIM + B::DIM;

    fn flatten(&self, out: &mut Vec<f64>) {
        self.0.flatten(out);
        self.1.flatten(out);
    }

    fn unflatten(scalars: &[f64]) -> (Self, &[f64]) {
        let (a, rest) = A::unflatten(scalars);
        let (b, rest) = B::unflatten(rest);
        ((a, b), rest)
    }
}

impl<A, const N: usize> Vector for [A; N]
where
    A: Vector,
{
    const DIM: usize = A::DIM * N;

    fn flatten(&self, out: &mut Vec<f64>) {
        for a in self {
            a.flatten(out);
        }
    }

    fn unflatten(mut scalars: &[f64]) -> (Self, &[f64]) {
        let array = core::array::from_fn(|_| {
            let (a, rest) = A::unflatten(scalars);
            scalars = rest;
            a
        });
        (array, scalars)
    }
}

/// The scalars of `a`.
pub fn scalars<A>(a: &A) -> Vec<f64>
where
    A: Vector,
{
    let mut out = Vec::with_capacity(A::DIM);
    a.flatten(&mut out);
    out
}
