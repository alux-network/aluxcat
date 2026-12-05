use core::fmt::{self, Debug, Display, Formatter};
use std::collections::HashMap;
use std::rc::Rc;

use crate::Scalar;

/// One output of one component.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Port {
    /// The component, by its index in the graph.
    pub node: usize,
    /// Which of its outputs.
    pub output: usize,
}

/// The ports carrying a value, shaped as its object is: one port per scalar, a pair per product.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Bus {
    /// A scalar, on one port.
    Port(Port),
    /// A product, as its two buses.
    Pair(Box<Bus>, Box<Bus>),
    /// A coproduct: a tag that is true on the right, and both alternatives' buses, the one not held
    /// carrying zeros.
    Sum {
        /// Whether the value is on the right.
        tag: Port,
        /// The left alternative's bus.
        left: Box<Bus>,
        /// The right alternative's bus.
        right: Box<Bus>,
    },
    /// An array, as its components' buses.
    Array(Vec<Bus>),
    /// The unit, on no port.
    Unit,
    /// A function: no wires of its own, but the components it adds wherever it is applied.
    Fn(Wiring),
}

/// How a function value wires a graph from its argument's bus, each time it is applied.
#[derive(Clone)]
pub struct Wiring(pub Rc<dyn Fn(&mut Graph, Bus) -> Bus>);

impl Wiring {
    /// Wires one application into `graph`, answering the result's bus.
    pub fn wire(&self, graph: &mut Graph, input: Bus) -> Bus {
        (self.0)(graph, input)
    }
}

impl Debug for Wiring {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("fn")
    }
}

/// Two wirings are equal when they are the same one.
impl PartialEq for Wiring {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Wiring {}

impl Bus {
    /// The bus's ports, left to right.
    pub fn ports(&self) -> Vec<Port> {
        match self {
            Bus::Port(port) => vec![*port],
            Bus::Pair(left, right) => {
                let mut ports = left.ports();
                ports.extend(right.ports());
                ports
            }
            Bus::Sum { tag, left, right } => {
                let mut ports = vec![*tag];
                ports.extend(left.ports());
                ports.extend(right.ports());
                ports
            }
            Bus::Array(buses) => buses.iter().flat_map(Bus::ports).collect(),
            Bus::Unit | Bus::Fn(_) => Vec::new(),
        }
    }
}

/// A component: what it is, the ports it reads, and how many outputs it has.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Node {
    /// The ports the component reads, in order.
    pub inputs: Vec<Port>,
    /// What the component computes, as it is drawn.
    pub label: String,
    /// How many outputs it has.
    pub outputs: usize,
}

/// A circuit: components wired port to port.
///
/// A component that computes what another already computes, from the same ports, is that
/// component: the graph shares it rather than adding it again.
#[derive(Clone, Debug, Default)]
pub struct Graph {
    nodes: Vec<Node>,
    shared: HashMap<Node, usize>,
    input: Vec<Scalar>,
}

impl Graph {
    /// Adds `label` reading `inputs` with `outputs` outputs, or answers the component that already
    /// does.
    pub fn component(&mut self, label: impl Into<String>, inputs: Vec<Port>, outputs: usize) -> usize {
        let node = Node { inputs, label: label.into(), outputs };
        if let Some(&index) = self.shared.get(&node) {
            return index;
        }
        let index = self.nodes.len();
        self.shared.insert(node.clone(), index);
        self.nodes.push(node);
        index
    }

    /// Adds a register: a component holding state between steps, never shared with another, whose
    /// inputs are wired later by [`Graph::wire_into`], since what it reads may depend on what it holds.
    pub fn register(&mut self, label: impl Into<String>, outputs: usize) -> usize {
        self.nodes.push(Node { inputs: Vec::new(), label: label.into(), outputs });
        self.nodes.len() - 1
    }

    /// Wires `inputs` into the register `node`.
    pub fn wire_into(&mut self, node: usize, inputs: Vec<Port>) {
        self.nodes[node].inputs = inputs;
    }

    /// What the input's wires carry, as its type states.
    pub fn input_scalars(&self) -> &[Scalar] {
        &self.input
    }

    /// States what the input's wires carry.
    pub fn set_input_scalars(&mut self, scalars: Vec<Scalar>) {
        self.input = scalars;
    }

    /// The components, in the order they were added.
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    /// The graph as Graphviz dot.
    pub fn dot(&self) -> Dot<'_> {
        Dot(self)
    }
}

/// A [`Graph`] written as Graphviz dot.
pub struct Dot<'g>(&'g Graph);

impl Display for Dot<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        writeln!(f, "digraph {{")?;
        writeln!(f, "  rankdir=LR;")?;
        writeln!(f, "  node [shape=Mrecord];")?;
        for (index, node) in self.0.nodes.iter().enumerate() {
            let label = node.label.replace('"', "\\\"").replace('{', "\\{").replace('}', "\\}");
            let ins = (0..node.inputs.len()).map(|i| format!("<i{i}>")).collect::<Vec<_>>().join("|");
            let outs = (0..node.outputs).map(|o| format!("<o{o}>")).collect::<Vec<_>>().join("|");
            let mut fields = Vec::new();
            if !ins.is_empty() {
                fields.push(format!("{{{ins}}}"));
            }
            fields.push(label);
            if !outs.is_empty() {
                fields.push(format!("{{{outs}}}"));
            }
            writeln!(f, "  c{index} [label=\"{{{}}}\"];", fields.join("|"))?;
        }
        for (index, node) in self.0.nodes.iter().enumerate() {
            for (i, port) in node.inputs.iter().enumerate() {
                writeln!(f, "  c{}:o{} -> c{index}:i{i};", port.node, port.output)?;
            }
        }
        write!(f, "}}")
    }
}
