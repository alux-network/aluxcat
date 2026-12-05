use crate::{Bus, Graph, Port, Wires, Wiring};
use aluxcat_category::{
    Apply, Cartesian, Category, Closed, Compose, Constant, Curry, Exl, Exr, Fork, Identity, It, Terminal,
};
use core::fmt::{self, Debug, Formatter};
use core::marker::PhantomData;
use std::rc::Rc;

/// The category of circuits: a morphism wires the components that compute it.
#[derive(Clone, Copy, Debug, Default)]
pub struct CircuitCat;

/// A circuit from `A` to `B`: given the bus carrying an `A`, it adds its components to a graph and
/// answers the bus carrying the `B`. The morphism of [`CircuitCat`].
pub struct Circuit<A, B> {
    pub(crate) wire: Rc<dyn Fn(&mut Graph, Bus) -> Bus>,
    objects: PhantomData<fn(A) -> B>,
}

impl<A, B> Circuit<A, B> {
    /// States a circuit by how it wires a graph.
    pub fn new(wire: impl Fn(&mut Graph, Bus) -> Bus + 'static) -> Self {
        Self { wire: Rc::new(wire), objects: PhantomData }
    }

    /// Wires the circuit into `graph` from the bus `input`, answering the output's bus.
    pub fn wire(&self, graph: &mut Graph, input: Bus) -> Bus {
        (self.wire)(graph, input)
    }

    /// The whole circuit: an `In` component whose outputs are the input's wires, the components the
    /// morphism adds, and an `Out` component reading the result.
    pub fn graph(&self) -> Graph
    where
        A: Wires,
    {
        let mut count = 0;
        let _ = A::bus(0, &mut count);
        let mut graph = Graph::default();
        let mut scalars = Vec::new();
        A::scalars(&mut scalars);
        graph.set_input_scalars(scalars);
        let input = graph.component("In", Vec::new(), count);
        let output = self.wire(&mut graph, A::bus(input, &mut 0));
        graph.component("Out", output.ports(), 0);
        graph
    }
}

impl<A, B> Clone for Circuit<A, B> {
    fn clone(&self) -> Self {
        Self { wire: self.wire.clone(), objects: PhantomData }
    }
}

impl<A, B> Debug for Circuit<A, B> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("circuit")
    }
}

/// A component computing `label` from the whole input bus, with one output.
pub(crate) fn component<A, B>(label: &'static str) -> Circuit<A, B> {
    Circuit::new(move |graph, input| {
        let node = graph.component(label, input.ports(), 1);
        Bus::Port(Port { node, output: 0 })
    })
}

impl Category for CircuitCat {
    type Hom<A, B> = Circuit<A, B>;
}

impl Cartesian for CircuitCat {
    type Prod<A, B> = (A, B);
}

impl Closed for CircuitCat {
    type Exp<A, B> = Circuit<A, B>;
}

impl Terminal for CircuitCat {
    type Unit = ();
}

impl<A> Identity<A> for CircuitCat {
    fn id(&self) -> Circuit<A, A> {
        Circuit::new(|_, input| input)
    }
}

impl<A, B, C> Compose<A, B, C> for CircuitCat {
    fn compose(&self, g: Circuit<B, C>, f: Circuit<A, B>) -> Circuit<A, C> {
        let (f, g) = (f.wire, g.wire);
        Circuit::new(move |graph, input| {
            let middle = f(graph, input);
            g(graph, middle)
        })
    }
}

impl<A, B> Exl<A, B> for CircuitCat {
    fn exl(&self) -> Circuit<(A, B), A> {
        Circuit::new(|_, input| match input {
            Bus::Pair(left, _) => *left,
            other => unreachable!("a product travels on a pair of buses, not {other:?}"),
        })
    }
}

impl<A, B> Exr<A, B> for CircuitCat {
    fn exr(&self) -> Circuit<(A, B), B> {
        Circuit::new(|_, input| match input {
            Bus::Pair(_, right) => *right,
            other => unreachable!("a product travels on a pair of buses, not {other:?}"),
        })
    }
}

impl<A, C, D> Fork<A, C, D> for CircuitCat {
    /// Both circuits read the same bus: its wires fan out.
    fn fork(&self, f: Circuit<A, C>, g: Circuit<A, D>) -> Circuit<A, (C, D)> {
        let (f, g) = (f.wire, g.wire);
        Circuit::new(move |graph, input| {
            let left = f(graph, input.clone());
            Bus::Pair(Box::new(left), Box::new(g(graph, input)))
        })
    }
}

impl<A> It<A> for CircuitCat {
    fn it(&self) -> Circuit<A, ()> {
        Circuit::new(|_, _| Bus::Unit)
    }
}

impl<A, B> Constant<A, B> for CircuitCat
where
    B: Debug,
{
    /// A constant is a component of no inputs, drawn as its value.
    fn constant(&self, b: B) -> Circuit<A, B> {
        let label = format!("{b:?}");
        Circuit::new(move |graph, _| {
            let node = graph.component(label.clone(), Vec::new(), 1);
            Bus::Port(Port { node, output: 0 })
        })
    }
}

/// A function value carries no wires: applying it adds its components where it is applied, on the
/// argument's bus, as concat's circuits inline a closure at its use.
impl<A, B> Apply<A, B> for CircuitCat {
    fn apply(&self) -> Circuit<(Circuit<A, B>, A), B> {
        Circuit::new(|graph, input| match input {
            Bus::Pair(f, a) => match *f {
                Bus::Fn(f) => f.wire(graph, *a),
                other => unreachable!("an exponential travels as a function, not {other:?}"),
            },
            other => unreachable!("a product travels on a pair, not {other:?}"),
        })
    }
}

impl<A, B, C> Curry<A, B, C> for CircuitCat {
    fn curry(&self, f: Circuit<(A, B), C>) -> Circuit<A, Circuit<B, C>> {
        let f = f.wire;
        Circuit::new(move |_, a| {
            let f = f.clone();
            Bus::Fn(Wiring(Rc::new(move |graph: &mut Graph, b| f(graph, Bus::Pair(Box::new(a.clone()), Box::new(b))))))
        })
    }
}
