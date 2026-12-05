use alux_ext::ext;
use aluxcat_circuit::{Graph, Port, Scalar, Width};
use core::fmt::{self, Display, Formatter};

/// A circuit holding a register: a GLSL function computes one step from its arguments alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stateful(pub String);

impl Display for Stateful {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "the register `{}` holds state between steps, which a GLSL function does not", self.0)
    }
}

impl core::error::Error for Stateful {}

/// A circuit written as GLSL.
#[ext(name = GlslExt)]
pub impl Graph {
    /// The GLSL function `name`: an `in` parameter per input wire, an `out` parameter per output
    /// wire, and one statement per component, so a shared component is computed once.
    ///
    /// # Errors
    ///
    /// [`Stateful`] when the circuit holds a register.
    fn glsl(&self, name: &str) -> Result<String, Stateful> {
        let scalars = self.scalars();
        let ty = |scalar: Scalar| match scalar {
            Scalar::Number => "float",
            Scalar::Integer(Width { signed: true, .. }) => "int",
            Scalar::Integer(_) => "uint",
            Scalar::Truth => "bool",
        };
        let wire = |port: &Port| self.wire_name(*port);
        let mut parameters = Vec::new();
        let mut body = Vec::new();
        for (index, node) in self.nodes().iter().enumerate() {
            let args: Vec<String> = node.inputs.iter().map(wire).collect();
            let label = node.label.as_str();
            if label == "In" {
                for (output, scalar) in scalars[index].iter().enumerate() {
                    parameters.push(format!("in {} i{output}", ty(*scalar)));
                }
                continue;
            }
            if label == "Out" {
                for (k, port) in node.inputs.iter().enumerate() {
                    parameters.push(format!("out {} o{k}", ty(scalars[port.node][port.output])));
                    body.push(format!("o{k} = {};", wire(port)));
                }
                continue;
            }
            if label.starts_with("state ") || label.starts_with("delay ") {
                return Err(Stateful(node.label.clone()));
            }
            for (output, scalar) in scalars[index].iter().enumerate() {
                let value = expression(label, &args, *scalar);
                let port = Port { node: index, output };
                body.push(format!("{} {} = {value};", ty(*scalar), self.wire_name(port)));
            }
        }
        let body: String = body.iter().flat_map(|line| ["    ", line.as_str(), "\n"]).collect();
        Ok(format!("void {name}({}) {{\n{body}}}\n", parameters.join(", ")))
    }
}

/// The GLSL expression a component computes from its arguments.
fn expression(label: &str, args: &[String], scalar: Scalar) -> String {
    let infix = |op: &str| format!("{} {op} {}", args[0], args[1]);
    let call = |function: &str| format!("{function}({})", args.join(", "));
    match label {
        "¬" => format!("!{}", args[0]),
        "∧" => infix("&&"),
        "∨" => infix("||"),
        "⊕" => infix("^^"),
        "==" => infix("=="),
        "≠" => infix("!="),
        "<" | ">" => infix(label),
        "≤" => infix("<="),
        "≥" => infix(">="),
        "negate" => format!("-{}", args[0]),
        "+" => infix("+"),
        "−" => infix("-"),
        "×" => infix("*"),
        "÷" | "quot" => infix("/"),
        "rem" => infix("%"),
        "recip" => format!("1.0 / {}", args[0]),
        "exp" | "log" | "sqrt" | "sin" | "cos" | "min" | "max" | "floor" | "ceil" | "trunc" => call(label),
        "mux" => format!("{} ? {} : {}", args[0], args[1], args[2]),
        _ if label.starts_with("as ") => match scalar {
            Scalar::Number => format!("float({})", args[0]),
            Scalar::Integer(Width { signed: true, .. }) => format!("int({})", args[0]),
            Scalar::Integer(_) => format!("uint({})", args[0]),
            Scalar::Truth => format!("bool({})", args[0]),
        },
        constant => literal(constant, scalar),
    }
}

/// A constant as a GLSL literal of what its wire carries: `true`, an integer, or a number with a
/// decimal point. `zero` is the zero of its wire.
fn literal(constant: &str, scalar: Scalar) -> String {
    let constant = if constant == "zero" { "0" } else { constant };
    match (scalar, constant) {
        (Scalar::Truth, "true") => "true".to_owned(),
        (Scalar::Truth, _) => "false".to_owned(),
        (Scalar::Integer(Width { signed: true, .. }), integer) => integer.to_owned(),
        (Scalar::Integer(_), natural) => format!("{natural}u"),
        (Scalar::Number, number) => {
            let value: f64 = number.parse().unwrap_or_else(|_| panic!("a numeric constant, not `{number}`"));
            let written = format!("{value:?}");
            if written.contains(['.', 'e', 'i', 'N']) { written } else { format!("{written}.0") }
        }
    }
}
