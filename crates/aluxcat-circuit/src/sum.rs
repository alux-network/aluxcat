use crate::{Bus, Circuit, CircuitCat, Graph, Port, Wires, Wiring};
use alux_shape::Sum2;
use aluxcat_category::{Cocartesian, Distl, Distr, Inl, Inr, Join};
use std::rc::Rc;

impl Cocartesian for CircuitCat {
    type Coprod<A, B> = Sum2<A, B>;
}

/// The bus of an `A` whose every wire carries zero, for the alternative a sum does not hold.
pub(crate) fn zeros<A>(graph: &mut Graph) -> Bus
where
    A: Wires,
{
    let mut count = 0;
    let _ = A::bus(0, &mut count);
    let node = if count == 0 { 0 } else { graph.component("zero", Vec::new(), count) };
    A::bus(node, &mut 0)
}

/// A constant tag: `true` on the right.
fn tag(graph: &mut Graph, right: bool) -> Port {
    Port { node: graph.component(if right { "true" } else { "false" }, Vec::new(), 1), output: 0 }
}

/// One `mux` per wire: `right` where `tag` holds, `left` where it does not.
fn select(graph: &mut Graph, tag: Port, left: Bus, right: Bus) -> Bus {
    match (left, right) {
        (Bus::Port(l), Bus::Port(r)) => Bus::Port(Port { node: graph.component("mux", vec![tag, r, l], 1), output: 0 }),
        (Bus::Pair(l1, l2), Bus::Pair(r1, r2)) => {
            let first = select(graph, tag, *l1, *r1);
            Bus::Pair(Box::new(first), Box::new(select(graph, tag, *l2, *r2)))
        }
        (Bus::Sum { tag: lt, left: ll, right: lr }, Bus::Sum { tag: rt, left: rl, right: rr }) => {
            let Bus::Port(chosen) = select(graph, tag, Bus::Port(lt), Bus::Port(rt)) else { unreachable!("a tag") };
            let left = select(graph, tag, *ll, *rl);
            Bus::Sum { tag: chosen, left: Box::new(left), right: Box::new(select(graph, tag, *lr, *rr)) }
        }
        (Bus::Array(left), Bus::Array(right)) => {
            Bus::Array(left.into_iter().zip(right).map(|(l, r)| select(graph, tag, l, r)).collect())
        }
        (Bus::Unit, Bus::Unit) => Bus::Unit,
        // A chosen function wires both where it is applied and selects between their results.
        (Bus::Fn(l), Bus::Fn(r)) => Bus::Fn(Wiring(Rc::new(move |graph: &mut Graph, input: Bus| {
            let left = l.wire(graph, input.clone());
            let right = r.wire(graph, input);
            select(graph, tag, left, right)
        }))),
        (left, right) => unreachable!("two branches answer buses of one shape, not {left:?} and {right:?}"),
    }
}

impl<A, B> Inl<A, B> for CircuitCat
where
    B: Wires + 'static,
{
    /// The value on the left, a `false` tag, and zeros on the right.
    fn inl(&self) -> Circuit<A, Sum2<A, B>> {
        Circuit::new(|graph, input| {
            let (tag, right) = (tag(graph, false), zeros::<B>(graph));
            Bus::Sum { tag, left: Box::new(input), right: Box::new(right) }
        })
    }
}

impl<A, B> Inr<A, B> for CircuitCat
where
    A: Wires + 'static,
{
    /// The value on the right, a `true` tag, and zeros on the left.
    fn inr(&self) -> Circuit<B, Sum2<A, B>> {
        Circuit::new(|graph, input| {
            let (tag, left) = (tag(graph, true), zeros::<A>(graph));
            Bus::Sum { tag, left: Box::new(left), right: Box::new(input) }
        })
    }
}

impl<A, B, C> Join<A, B, C> for CircuitCat {
    /// Both branches, each on its alternative's wires, and a `mux` per output wire.
    fn join(&self, f: Circuit<A, C>, g: Circuit<B, C>) -> Circuit<Sum2<A, B>, C> {
        let (f, g) = (f.wire, g.wire);
        Circuit::new(move |graph, input| {
            let Bus::Sum { tag, left, right } = input else { unreachable!("a coproduct travels on a sum bus") };
            let (left, right) = (f(graph, *left), g(graph, *right));
            select(graph, tag, left, right)
        })
    }
}

impl<A, U, V> Distl<A, U, V> for CircuitCat {
    /// Rewiring: the pair's left goes beside both alternatives.
    fn distl(&self) -> Circuit<(A, Sum2<U, V>), Sum2<(A, U), (A, V)>> {
        Circuit::new(|_, input| {
            let Bus::Pair(a, sum) = input else { unreachable!("a product travels on a pair") };
            let Bus::Sum { tag, left, right } = *sum else { unreachable!("a coproduct travels on a sum bus") };
            let (au, av) = (Bus::Pair(a.clone(), left), Bus::Pair(a, right));
            Bus::Sum { tag, left: Box::new(au), right: Box::new(av) }
        })
    }
}

impl<U, V, B> Distr<U, V, B> for CircuitCat {
    /// Rewiring: the pair's right goes beside both alternatives.
    fn distr(&self) -> Circuit<(Sum2<U, V>, B), Sum2<(U, B), (V, B)>> {
        Circuit::new(|_, input| {
            let Bus::Pair(sum, b) = input else { unreachable!("a product travels on a pair") };
            let Bus::Sum { tag, left, right } = *sum else { unreachable!("a coproduct travels on a sum bus") };
            let (ub, vb) = (Bus::Pair(left, b.clone()), Bus::Pair(right, b));
            Bus::Sum { tag, left: Box::new(ub), right: Box::new(vb) }
        })
    }
}
