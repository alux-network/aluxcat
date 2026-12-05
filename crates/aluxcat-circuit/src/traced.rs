use crate::{Bus, Circuit, CircuitCat, Wires};
use aluxcat_traced::{Delay, Feedback};
use core::fmt::Debug;

impl<A> Delay<A> for CircuitCat
where
    A: Wires + Debug,
{
    /// A register holding the input for one step, starting at `initial`.
    fn delay(&self, initial: A) -> Circuit<A, A> {
        let label = format!("delay {initial:?}");
        Circuit::new(move |graph, input| {
            let ports = input.ports();
            let node = graph.register(label.clone(), ports.len());
            graph.wire_into(node, ports);
            A::bus(node, &mut 0)
        })
    }
}

impl<A, B, C> Feedback<A, B, C> for CircuitCat
where
    C: Wires + Debug,
{
    /// A state register beside the input, wired back from the next state the body answers.
    fn feedback(&self, initial: C, f: Circuit<(A, C), (B, C)>) -> Circuit<A, B> {
        let label = format!("state {initial:?}");
        let body = f.wire;
        Circuit::new(move |graph, input| {
            let mut count = 0;
            let _ = C::bus(0, &mut count);
            let state = graph.register(label.clone(), count);
            let held = C::bus(state, &mut 0);
            let Bus::Pair(output, next) = body(graph, Bus::Pair(Box::new(input), Box::new(held))) else {
                unreachable!("a product travels on a pair of buses")
            };
            graph.wire_into(state, next.ports());
            *output
        })
    }
}
