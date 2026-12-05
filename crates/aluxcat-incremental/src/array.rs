use crate::{Inc, IncCat};
use aluxcat_array::{Indexed, Project, Tabulate};
use std::rc::Rc;

impl Indexed for IncCat {
    type Arr<A, const N: usize> = [A; N];
}

impl<A, const N: usize> Project<A, N> for IncCat
where
    A: 'static,
{
    /// The component changes by its own change.
    fn project(&self, index: usize) -> Inc<[A; N], A> {
        let at = move |xs: [A; N]| xs.into_iter().nth(index).expect("an index below the array's length");
        Inc::new(move |xs| (at(xs), Rc::new(at)))
    }
}

impl<A, B, const N: usize> Tabulate<A, B, N> for IncCat
where
    A: Clone + 'static,
    B: 'static,
{
    fn tabulate(&self, fs: [Inc<A, B>; N]) -> Inc<A, [B; N]> {
        Inc::new(move |a: A| {
            let (values, changes): (Vec<B>, Vec<_>) = fs.iter().map(|f| f.at(a.clone())).unzip();
            let values: [B; N] = values.try_into().ok().expect("one value per morphism");
            (values, Rc::new(move |da: A| core::array::from_fn(|i| changes[i](da.clone()))))
        })
    }
}
