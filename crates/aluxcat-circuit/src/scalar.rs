//! What each wire of a circuit carries, as code written from the circuit types it.

use crate::{Graph, Port};
use core::fmt::{self, Display, Formatter};
use core::str::FromStr;

/// What one wire carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scalar {
    /// A floating-point number.
    Number,
    /// An integer of a fixed width.
    Integer(Width),
    /// A truth value.
    Truth,
}

/// The width of an integer wire: its bits, and whether they are two's complement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Width {
    /// The number of bits.
    pub bits: u8,
    /// Whether the integer is signed.
    pub signed: bool,
}

impl Width {
    /// `i64`, the width an integer constant nothing else determines takes.
    pub const I64: Width = Width { bits: 64, signed: true };
}

impl Display for Scalar {
    /// The Rust type the wire carries: `f64`, `i32`, `u8`, or `bool`.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Scalar::Number => f.write_str("f64"),
            Scalar::Integer(Width { bits, signed }) => write!(f, "{}{bits}", if *signed { 'i' } else { 'u' }),
            Scalar::Truth => f.write_str("bool"),
        }
    }
}

impl FromStr for Scalar {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, String> {
        let integer = |signed, bits: &str| {
            let bits =
                if bits == "size" { 64 } else { bits.parse().map_err(|_| format!("not a scalar type: {name}"))? };
            Ok(Scalar::Integer(Width { bits, signed }))
        };
        match name {
            "f32" | "f64" => Ok(Scalar::Number),
            "bool" => Ok(Scalar::Truth),
            _ if name.starts_with('i') => integer(true, &name[1..]),
            _ if name.starts_with('u') => integer(false, &name[1..]),
            _ => Err(format!("not a scalar type: {name}")),
        }
    }
}

/// The components whose output is a truth value.
const TRUTHS: [&str; 12] = ["¬", "∧", "∨", "⊕", "==", "≠", "<", ">", "≤", "≥", "true", "false"];

/// The components whose every input is a truth value.
const ON_TRUTHS: [&str; 4] = ["¬", "∧", "∨", "⊕"];

/// The components whose inputs and output all carry one scalar.
const UNIFORM: [&str; 18] = [
    "negate", "+", "−", "×", "÷", "recip", "min", "max", "quot", "rem", "exp", "log", "sqrt", "sin", "cos", "floor",
    "ceil", "trunc",
];

/// The comparisons: their inputs carry one scalar.
const COMPARISONS: [&str; 6] = ["==", "≠", "<", ">", "≤", "≥"];

/// The label of a conversion to `scalar`.
pub fn convert_label(scalar: Scalar) -> String {
    format!("as {scalar}")
}

/// What a wire is known to carry while it is inferred: nothing yet, some integer, or a scalar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Known {
    Nothing,
    SomeInteger,
    Exactly(Scalar),
}

impl Known {
    fn join(self, other: Known) -> Known {
        match (self, other) {
            (Known::Exactly(scalar), _) | (_, Known::Exactly(scalar)) => Known::Exactly(scalar),
            (Known::SomeInteger, _) | (_, Known::SomeInteger) => Known::SomeInteger,
            _ => Known::Nothing,
        }
    }

    fn scalar(self) -> Scalar {
        match self {
            Known::Nothing => Scalar::Number,
            Known::SomeInteger => Scalar::Integer(Width::I64),
            Known::Exactly(scalar) => scalar,
        }
    }
}

/// Whether a constant's label is an integer as Rust writes one: digits, with no point or exponent.
fn integer_constant(label: &str) -> bool {
    label.parse::<i128>().is_ok() || label.parse::<u128>().is_ok()
}

impl Graph {
    /// What each output of each component carries, by its index.
    ///
    /// The input carries what its type states, and a conversion what it converts to. A truth component
    /// answers a truth value and reads truth values where its operation does: the connectives' inputs
    /// and a `mux`'s selector. Arithmetic reads and answers one scalar, a comparison reads one, and a
    /// `mux` and a register answer what is wired into them. A wire nothing determines carries a
    /// number, or an `i64` when it is an integer constant or reaches `quot` or `rem`.
    pub fn scalars(&self) -> Vec<Vec<Scalar>> {
        let nodes = self.nodes();
        let mut known: Vec<Vec<Known>> = nodes
            .iter()
            .map(|node| {
                let label = node.label.as_str();
                if label == "In" {
                    return self.input_scalars().iter().map(|scalar| Known::Exactly(*scalar)).collect();
                }
                let one = if TRUTHS.contains(&label) {
                    Known::Exactly(Scalar::Truth)
                } else if let Some(scalar) = label.strip_prefix("as ").and_then(|name| name.parse().ok()) {
                    Known::Exactly(scalar)
                } else if node.inputs.is_empty() && integer_constant(label) {
                    Known::SomeInteger
                } else if node.inputs.is_empty() && label.parse::<f64>().is_ok() {
                    Known::Exactly(Scalar::Number)
                } else {
                    Known::Nothing
                };
                vec![one; node.outputs]
            })
            .collect();
        loop {
            let mut changed = false;
            let mut unify = |known: &mut Vec<Vec<Known>>, ports: &[Port], seed: Known| {
                let joined = ports.iter().fold(seed, |joined, port| joined.join(known[port.node][port.output]));
                for port in ports {
                    if known[port.node][port.output] != joined {
                        known[port.node][port.output] = joined;
                        changed = true;
                    }
                }
            };
            for (index, node) in nodes.iter().enumerate() {
                let label = node.label.as_str();
                let output = Port { node: index, output: 0 };
                if ON_TRUTHS.contains(&label) {
                    for port in &node.inputs {
                        unify(&mut known, &[*port], Known::Exactly(Scalar::Truth));
                    }
                } else if UNIFORM.contains(&label) {
                    let mut ports = node.inputs.clone();
                    ports.push(output);
                    let seed = if label == "quot" || label == "rem" { Known::SomeInteger } else { Known::Nothing };
                    unify(&mut known, &ports, seed);
                } else if COMPARISONS.contains(&label) {
                    unify(&mut known, &node.inputs, Known::Nothing);
                } else if label == "mux"
                    && let [tag, right, left] = node.inputs.as_slice()
                {
                    unify(&mut known, &[*tag], Known::Exactly(Scalar::Truth));
                    unify(&mut known, &[*right, *left, output], Known::Nothing);
                } else if label.starts_with("state ") || label.starts_with("delay ") {
                    for (k, port) in node.inputs.iter().enumerate() {
                        unify(&mut known, &[*port, Port { node: index, output: k }], Known::Nothing);
                    }
                }
            }
            if !changed {
                return known.into_iter().map(|outputs| outputs.into_iter().map(Known::scalar).collect()).collect();
            }
        }
    }
}

impl Graph {
    /// The name code written from the circuit gives a wire: `i0`, `i1`, … for the input's, `n5` for a
    /// component's one output, and `n5_0`, `n5_1`, … for each of several.
    pub fn wire_name(&self, port: Port) -> String {
        let node = &self.nodes()[port.node];
        if node.label == "In" {
            format!("i{}", port.output)
        } else if node.outputs == 1 {
            format!("n{}", port.node)
        } else {
            format!("n{}_{}", port.node, port.output)
        }
    }
}
