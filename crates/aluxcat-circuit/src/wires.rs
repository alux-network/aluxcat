use crate::{Bus, Port, Scalar};
use alux_shape::Sum2;

/// How many wires a value of a type travels on, and how they make its bus: one per scalar.
pub trait Wires {
    /// The bus of a value whose wires are the outputs of `node`, numbered on from `next`.
    fn bus(node: usize, next: &mut usize) -> Bus;

    /// What each of the value's wires carries, in order, pushed onto `out`.
    fn scalars(out: &mut Vec<Scalar>);
}

/// States `Wires` for scalar types: one wire each.
macro_rules! scalar {
    ($($ty:ty),+) => {$(
        impl Wires for $ty {
            fn scalars(out: &mut Vec<Scalar>) {
                out.push(stringify!($ty).parse().expect("a scalar type"));
            }

            fn bus(node: usize, next: &mut usize) -> Bus {
                let output = *next;
                *next += 1;
                Bus::Port(Port { node, output })
            }
        }
    )+};
}

scalar!(bool, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64);

impl Wires for () {
    fn scalars(_: &mut Vec<Scalar>) {}

    fn bus(_: usize, _: &mut usize) -> Bus {
        Bus::Unit
    }
}

impl<A, B> Wires for (A, B)
where
    A: Wires,
    B: Wires,
{
    fn scalars(out: &mut Vec<Scalar>) {
        A::scalars(out);
        B::scalars(out);
    }

    fn bus(node: usize, next: &mut usize) -> Bus {
        let left = A::bus(node, next);
        Bus::Pair(Box::new(left), Box::new(B::bus(node, next)))
    }
}

impl<A, B> Wires for Sum2<A, B>
where
    A: Wires,
    B: Wires,
{
    fn scalars(out: &mut Vec<Scalar>) {
        out.push(Scalar::Truth);
        A::scalars(out);
        B::scalars(out);
    }

    /// A tag wire, then the left alternative's wires, then the right's.
    fn bus(node: usize, next: &mut usize) -> Bus {
        let tag = Port { node, output: *next };
        *next += 1;
        let left = A::bus(node, next);
        Bus::Sum { tag, left: Box::new(left), right: Box::new(B::bus(node, next)) }
    }
}

impl<A, const N: usize> Wires for [A; N]
where
    A: Wires,
{
    fn scalars(out: &mut Vec<Scalar>) {
        for _ in 0..N {
            A::scalars(out);
        }
    }

    /// Each component's wires, in order.
    fn bus(node: usize, next: &mut usize) -> Bus {
        Bus::Array((0..N).map(|_| A::bus(node, next)).collect())
    }
}
