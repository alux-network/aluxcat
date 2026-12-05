//! The linear maps as circuits: zero, scaling, and sums, wire by wire.

use crate::{Bus, Circuit, CircuitCat, Graph, Port, Wires, sum::zeros};
use aluxcat_linear::{Jam, Scale, Zero};

impl<A, B> Zero<A, B> for CircuitCat
where
    B: Wires,
{
    /// A zero on every wire of the output.
    fn zero(&self) -> Circuit<A, B> {
        Circuit::new(|graph, _| zeros::<B>(graph))
    }
}

impl Scale<f64> for CircuitCat {
    /// `×` by the constant `s`.
    fn scale(&self, s: f64) -> Circuit<f64, f64> {
        Circuit::new(move |graph, input| {
            let [x] = input.ports()[..] else { unreachable!("a number travels on one wire") };
            let factor = graph.component(format!("{s:?}"), Vec::new(), 1);
            let node = graph.component("×", vec![Port { node: factor, output: 0 }, x], 1);
            Bus::Port(Port { node, output: 0 })
        })
    }
}

impl<A> Jam<A> for CircuitCat {
    /// `+` wire by wire.
    fn jam(&self) -> Circuit<(A, A), A> {
        Circuit::new(|graph, input| match input {
            Bus::Pair(left, right) => added(graph, *left, *right),
            other => unreachable!("a pair travels on a pair, not {other:?}"),
        })
    }
}

/// One `+` per wire of two buses of one shape.
fn added(graph: &mut Graph, left: Bus, right: Bus) -> Bus {
    match (left, right) {
        (Bus::Port(l), Bus::Port(r)) => Bus::Port(Port { node: graph.component("+", vec![l, r], 1), output: 0 }),
        (Bus::Pair(l1, l2), Bus::Pair(r1, r2)) => {
            let first = added(graph, *l1, *r1);
            Bus::Pair(Box::new(first), Box::new(added(graph, *l2, *r2)))
        }
        (Bus::Array(left), Bus::Array(right)) => {
            Bus::Array(left.into_iter().zip(right).map(|(l, r)| added(graph, l, r)).collect())
        }
        (Bus::Unit, Bus::Unit) => Bus::Unit,
        (left, right) => unreachable!("vectors to add travel on buses of one shape, not {left:?} and {right:?}"),
    }
}
