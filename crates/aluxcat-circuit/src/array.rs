use crate::{Bus, Circuit, CircuitCat};
use aluxcat_array::{Indexed, Project, Tabulate};

impl Indexed for CircuitCat {
    type Arr<A, const N: usize> = [A; N];
}

impl<A, const N: usize> Project<A, N> for CircuitCat {
    /// Rewiring: the component's bus.
    fn project(&self, index: usize) -> Circuit<[A; N], A> {
        Circuit::new(move |_, input| match input {
            Bus::Array(mut buses) => buses.swap_remove(index),
            other => unreachable!("an array travels on an array of buses, not {other:?}"),
        })
    }
}

impl<A, B, const N: usize> Tabulate<A, B, N> for CircuitCat {
    /// Every circuit reads the same bus: its wires fan out.
    fn tabulate(&self, fs: [Circuit<A, B>; N]) -> Circuit<A, [B; N]> {
        let wires: Vec<_> = fs.into_iter().map(|f| f.wire).collect();
        Circuit::new(move |graph, input| Bus::Array(wires.iter().map(|wire| wire(graph, input.clone())).collect()))
    }
}
