use crate::{Vector, scalars};
use aluxcat_category::{Cartesian, Category, Compose, Denote, Exl, Exr, Fork, Identity, It, Terminal};
use aluxcat_linear::{Jam, Scale, Zero};
use core::fmt::{self, Debug, Formatter};
use core::marker::PhantomData;

/// The category of linear maps between vectors of scalars, each written as its matrix: concat's `L`.
#[derive(Clone, Copy, Debug, Default)]
pub struct MatrixCat;

/// A linear map from `A` to `B` as a `B::DIM × A::DIM` matrix, row-major: the morphism of [`MatrixCat`].
pub struct Matrix<A, B> {
    rows: Vec<Vec<f64>>,
    objects: PhantomData<fn(A) -> B>,
}

impl<A, B> Matrix<A, B> {
    /// The map whose matrix is `rows`, one row per scalar of `B`, each with one entry per scalar of `A`.
    pub fn new(rows: Vec<Vec<f64>>) -> Self {
        Self { rows, objects: PhantomData }
    }

    /// The matrix, one row per scalar of `B`.
    pub fn rows(&self) -> &[Vec<f64>] {
        &self.rows
    }

    /// The transpose: the map from `B` back to `A`, the reverse-mode derivative of a forward one.
    pub fn transpose(&self) -> Matrix<B, A>
    where
        A: Vector,
    {
        Matrix::new((0..A::DIM).map(|j| self.rows.iter().map(|row| row[j]).collect()).collect())
    }
}

impl<A, B> Clone for Matrix<A, B> {
    fn clone(&self) -> Self {
        Self::new(self.rows.clone())
    }
}

impl<A, B> PartialEq for Matrix<A, B> {
    fn eq(&self, other: &Self) -> bool {
        self.rows == other.rows
    }
}

impl<A, B> Debug for Matrix<A, B> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Debug::fmt(&self.rows, f)
    }
}

/// The `rows × columns` matrix whose entry at `(i, j)` is `entry(i, j)`.
fn tabulate<A, B>(rows: usize, columns: usize, entry: impl Fn(usize, usize) -> f64) -> Matrix<A, B> {
    Matrix::new((0..rows).map(|i| (0..columns).map(|j| entry(i, j)).collect()).collect())
}

/// The identity matrix of `n`, shifted right by `offset` columns in a matrix `columns` wide.
fn selection<A, B>(n: usize, offset: usize, columns: usize) -> Matrix<A, B> {
    tabulate(n, columns, |i, j| if j == i + offset { 1.0 } else { 0.0 })
}

impl Category for MatrixCat {
    type Hom<A, B> = Matrix<A, B>;
}

impl Cartesian for MatrixCat {
    type Prod<A, B> = (A, B);
}

impl Terminal for MatrixCat {
    type Unit = ();
}

impl<A> Identity<A> for MatrixCat
where
    A: Vector,
{
    fn id(&self) -> Matrix<A, A> {
        selection(A::DIM, 0, A::DIM)
    }
}

impl<A, B, C> Compose<A, B, C> for MatrixCat
where
    A: Vector,
    B: Vector,
{
    /// The matrix product `g · f`.
    fn compose(&self, g: Matrix<B, C>, f: Matrix<A, B>) -> Matrix<A, C> {
        tabulate(g.rows.len(), A::DIM, |i, j| (0..B::DIM).map(|k| g.rows[i][k] * f.rows[k][j]).sum())
    }
}

impl<A, B> Exl<A, B> for MatrixCat
where
    A: Vector,
    B: Vector,
{
    /// `[I 0]`.
    fn exl(&self) -> Matrix<(A, B), A> {
        selection(A::DIM, 0, A::DIM + B::DIM)
    }
}

impl<A, B> Exr<A, B> for MatrixCat
where
    A: Vector,
    B: Vector,
{
    /// `[0 I]`.
    fn exr(&self) -> Matrix<(A, B), B> {
        selection(B::DIM, A::DIM, A::DIM + B::DIM)
    }
}

impl<A, C, D> Fork<A, C, D> for MatrixCat {
    /// `f` stacked above `g`.
    fn fork(&self, f: Matrix<A, C>, g: Matrix<A, D>) -> Matrix<A, (C, D)> {
        Matrix::new(f.rows.into_iter().chain(g.rows).collect())
    }
}

impl<A> It<A> for MatrixCat {
    /// The matrix of no rows.
    fn it(&self) -> Matrix<A, ()> {
        Matrix::new(Vec::new())
    }
}

impl<A, B> Zero<A, B> for MatrixCat
where
    A: Vector,
    B: Vector,
{
    fn zero(&self) -> Matrix<A, B> {
        tabulate(B::DIM, A::DIM, |_, _| 0.0)
    }
}

impl Scale<f64> for MatrixCat {
    /// The `1 × 1` matrix `[s]`.
    fn scale(&self, s: f64) -> Matrix<f64, f64> {
        Matrix::new(vec![vec![s]])
    }
}

impl<A> Jam<A> for MatrixCat
where
    A: Vector,
{
    /// `[I I]`.
    fn jam(&self) -> Matrix<(A, A), A> {
        tabulate(A::DIM, 2 * A::DIM, |i, j| if j % A::DIM == i { 1.0 } else { 0.0 })
    }
}

impl<A, B> Denote<A, B> for MatrixCat
where
    A: Vector,
    B: Vector,
{
    /// The matrix times the scalars of `a`.
    fn denote(&self, f: &Matrix<A, B>, a: A) -> B {
        let x = scalars(&a);
        let y: Vec<f64> = f.rows.iter().map(|row| row.iter().zip(&x).map(|(m, v)| m * v).sum()).collect();
        B::unflatten(&y).0
    }
}
