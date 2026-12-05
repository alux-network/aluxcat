//! Perfect binary trees as nested pairs, concat's `RBin`: a leaf is a number and a tree of depth
//! `n + 1` is a pair of trees of depth `n`, so its size is a type-level constant. A tree is an object
//! of every category with products, and the scan below is built by recursion over its type.

use aluxcat_category::{Cartesian, Compose, Constant, Exl, Exr, Fork, Identity};
use aluxcat_num::Num;

/// A tree's number of leaves, known from its type: concat's `Nat` index.
pub trait Size {
    /// The number of leaves.
    const SIZE: usize;
}

impl Size for f64 {
    const SIZE: usize = 1;
}

impl<T> Size for (T, T)
where
    T: Size,
{
    const SIZE: usize = 2 * T::SIZE;
}

/// The exclusive prefix sums of a tree's leaves, with their total.
pub trait Scan<T>: Cartesian {
    /// `scan`: each leaf replaced by the sum of the leaves before it, beside the sum of all.
    fn scan(&self) -> Self::Hom<T, Self::Prod<T, f64>>;
}

/// A number added to every leaf.
pub trait Shift<T>: Cartesian {
    /// `(t, k) ↦ t` with `k` added to each leaf.
    fn shift(&self) -> Self::Hom<Self::Prod<T, f64>, T>;
}

impl<K> Scan<f64> for K
where
    K: Cartesian<Prod<f64, f64> = (f64, f64)> + Constant<f64, f64> + Identity<f64> + Fork<f64, f64, f64>,
{
    /// A leaf: nothing before it, and itself in all.
    fn scan(&self) -> K::Hom<f64, (f64, f64)> {
        self.fork(self.constant(0.0), self.id())
    }
}

impl<K> Shift<f64> for K
where
    K: Num<f64> + Cartesian<Prod<f64, f64> = (f64, f64)>,
{
    fn shift(&self) -> K::Hom<(f64, f64), f64> {
        self.add()
    }
}

impl<K, T> Scan<(T, T)> for K
where
    K: Scan<T> + Shift<T> + Num<f64>,
    K: Cartesian<Prod<T, T> = (T, T)>
        + Cartesian<Prod<T, f64> = (T, f64)>
        + Cartesian<Prod<(T, T), f64> = ((T, T), f64)>,
    K: Cartesian<Prod<(T, f64), (T, f64)> = ((T, f64), (T, f64))> + Cartesian<Prod<f64, f64> = (f64, f64)>,
    K: Exl<T, T> + Exr<T, T> + Exl<T, f64> + Exr<T, f64> + Exl<(T, f64), (T, f64)> + Exr<(T, f64), (T, f64)>,
    K: Compose<(T, T), T, (T, f64)> + Fork<(T, T), (T, f64), (T, f64)>,
    K: Compose<((T, f64), (T, f64)), (T, f64), T> + Compose<((T, f64), (T, f64)), (T, f64), f64>,
    K: Fork<((T, f64), (T, f64)), T, f64> + Compose<((T, f64), (T, f64)), (f64, f64), f64>,
    K: Fork<((T, f64), (T, f64)), f64, f64> + Fork<((T, f64), (T, f64)), T, T>,
    K: Fork<((T, f64), (T, f64)), (T, T), f64> + Compose<(T, T), ((T, f64), (T, f64)), ((T, T), f64)>,
{
    /// Both halves scanned at once; the right half's prefixes shifted by the left half's total.
    fn scan(&self) -> K::Hom<(T, T), ((T, T), f64)> {
        type Halves<T> = ((T, f64), (T, f64));
        let left = Compose::<(T, T), T, (T, f64)>::compose(self, self.scan(), Exl::<T, T>::exl(self));
        let right = Compose::<(T, T), T, (T, f64)>::compose(self, self.scan(), Exr::<T, T>::exr(self));
        let halves = self.fork(left, right);
        let part = |side: K::Hom<Halves<T>, (T, f64)>, pick: K::Hom<(T, f64), T>| {
            Compose::<Halves<T>, (T, f64), T>::compose(self, pick, side)
        };
        let total = |side: K::Hom<Halves<T>, (T, f64)>| {
            Compose::<Halves<T>, (T, f64), f64>::compose(self, Exr::<T, f64>::exr(self), side)
        };
        let l = || Exl::<(T, f64), (T, f64)>::exl(self);
        let r = || Exr::<(T, f64), (T, f64)>::exr(self);
        let prefixes_left = part(l(), Exl::<T, f64>::exl(self));
        let prefixes_right = part(r(), Exl::<T, f64>::exl(self));
        let shifted = Compose::<Halves<T>, (T, f64), T>::compose(
            self,
            self.shift(),
            Fork::<Halves<T>, T, f64>::fork(self, prefixes_right, total(l())),
        );
        let sum = Compose::<Halves<T>, (f64, f64), f64>::compose(
            self,
            self.add(),
            Fork::<Halves<T>, f64, f64>::fork(self, total(l()), total(r())),
        );
        let whole = Fork::<Halves<T>, (T, T), f64>::fork(
            self,
            Fork::<Halves<T>, T, T>::fork(self, prefixes_left, shifted),
            sum,
        );
        Compose::<(T, T), Halves<T>, ((T, T), f64)>::compose(self, whole, halves)
    }
}

impl<K, T> Shift<(T, T)> for K
where
    K: Shift<T>,
    K: Cartesian<Prod<T, T> = (T, T)>
        + Cartesian<Prod<T, f64> = (T, f64)>
        + Cartesian<Prod<(T, T), f64> = ((T, T), f64)>,
    K: Exl<(T, T), f64> + Exr<(T, T), f64> + Exl<T, T> + Exr<T, T>,
    K: Compose<((T, T), f64), (T, T), T> + Fork<((T, T), f64), T, f64> + Compose<((T, T), f64), (T, f64), T>,
    K: Fork<((T, T), f64), T, T>,
{
    /// Each half shifted.
    fn shift(&self) -> K::Hom<((T, T), f64), (T, T)> {
        let half = |pick: K::Hom<(T, T), T>| {
            let tree = Compose::<((T, T), f64), (T, T), T>::compose(self, pick, Exl::<(T, T), f64>::exl(self));
            let both = Fork::<((T, T), f64), T, f64>::fork(self, tree, Exr::<(T, T), f64>::exr(self));
            Compose::<((T, T), f64), (T, f64), T>::compose(self, self.shift(), both)
        };
        let (left, right) = (half(Exl::<T, T>::exl(self)), half(Exr::<T, T>::exr(self)));
        Fork::<((T, T), f64), T, T>::fork(self, left, right)
    }
}
