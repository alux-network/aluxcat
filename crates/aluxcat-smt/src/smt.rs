use alux_ext::ext;
use aluxcat_circuit::{Graph, Port, Scalar};
use core::fmt::{self, Display, Formatter};

/// A circuit holding a register: SMT definitions state one step, with no state between steps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stateful(pub String);

impl Display for Stateful {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "the register `{}` holds state between steps, which one SMT step does not", self.0)
    }
}

impl core::error::Error for Stateful {}

/// The elementary functions, which SMT-LIB's real arithmetic leaves uninterpreted.
const UNINTERPRETED: [&str; 5] = ["exp", "log", "sqrt", "sin", "cos"];

/// A circuit written as SMT-LIB.
#[ext(name = SmtExt)]
pub impl Graph {
    /// SMT-LIB 2 definitions of the circuit: a constant per input wire, `i0`, `i1`, …, a definition
    /// per component, and one per output wire, `o0`, `o1`, …. A solver can then be asked about them,
    /// as `(assert (> o0 i0))`.
    ///
    /// Numbers are `Real` and integers `Int`, unbounded, so what a solver concludes about them holds
    /// while they do not overflow. The elementary functions are declared and left uninterpreted, so what a
    /// solver concludes holds whatever they compute.
    ///
    /// # Errors
    ///
    /// [`Stateful`] when the circuit holds a register.
    fn smt(&self) -> Result<String, Stateful> {
        let scalars = self.scalars();
        let sort = |scalar: Scalar| match scalar {
            Scalar::Number => "Real",
            Scalar::Integer(_) => "Int",
            Scalar::Truth => "Bool",
        };
        let wire = |port: &Port| self.wire_name(*port);
        let mut lines = Vec::new();
        let mut declared = Vec::new();
        for (index, node) in self.nodes().iter().enumerate() {
            let args: Vec<String> = node.inputs.iter().map(wire).collect();
            let label = node.label.as_str();
            if label == "In" {
                for (output, scalar) in scalars[index].iter().enumerate() {
                    lines.push(format!("(declare-const i{output} {})", sort(*scalar)));
                }
                continue;
            }
            if label == "Out" {
                for (k, port) in node.inputs.iter().enumerate() {
                    let scalar = scalars[port.node][port.output];
                    lines.push(format!("(define-fun o{k} () {} {})", sort(scalar), wire(port)));
                }
                continue;
            }
            if label.starts_with("state ") || label.starts_with("delay ") {
                return Err(Stateful(node.label.clone()));
            }
            if UNINTERPRETED.contains(&label) && !declared.contains(&label) {
                declared.push(label);
                lines.push(format!("(declare-fun {label} (Real) Real)"));
            }
            for (output, scalar) in scalars[index].iter().enumerate() {
                let from = node.inputs.first().map(|port| scalars[port.node][port.output]);
                let value = expression(label, &args, *scalar, from);
                let port = Port { node: index, output };
                lines.push(format!("(define-fun {} () {} {value})", self.wire_name(port), sort(*scalar)));
            }
        }
        Ok(lines.iter().flat_map(|line| [line.as_str(), "\n"]).collect())
    }
}

/// The SMT-LIB term a component computes from its arguments.
/// `from` is what its first input carries.
fn expression(label: &str, args: &[String], scalar: Scalar, from: Option<Scalar>) -> String {
    let apply = |op: &str| format!("({op} {})", args.join(" "));
    let quot = |a: &str, b: &str| {
        format!("(ite (= (< {a} 0) (< {b} 0)) (div (abs {a}) (abs {b})) (- (div (abs {a}) (abs {b}))))")
    };
    match label {
        "¬" => apply("not"),
        "∧" => apply("and"),
        "∨" => apply("or"),
        "⊕" => apply("xor"),
        "==" => apply("="),
        "≠" => apply("distinct"),
        "<" | ">" => apply(label),
        "≤" => apply("<="),
        "≥" => apply(">="),
        "negate" | "−" => apply("-"),
        "+" => apply("+"),
        "×" => apply("*"),
        "÷" => apply("/"),
        "quot" => quot(&args[0], &args[1]),
        "rem" => format!("(- {0} (* {1} {2}))", args[0], args[1], quot(&args[0], &args[1])),
        _ if label.starts_with("as ") => match (from, scalar) {
            (Some(Scalar::Number), Scalar::Integer(_)) => {
                format!("(ite (< {0} 0.0) (- (to_int (- {0}))) (to_int {0}))", args[0])
            }
            (Some(Scalar::Integer(_)), Scalar::Number) => format!("(to_real {})", args[0]),
            (Some(Scalar::Truth), Scalar::Integer(_)) => format!("(ite {} 1 0)", args[0]),
            _ => args[0].clone(),
        },
        "recip" => format!("(/ 1.0 {})", args[0]),
        "floor" => format!("(to_real (to_int {}))", args[0]),
        "ceil" => format!("(- (to_real (to_int (- {}))))", args[0]),
        "trunc" => format!("(ite (< {0} 0.0) (- (to_real (to_int (- {0})))) (to_real (to_int {0})))", args[0]),
        "min" => format!("(ite (<= {0} {1}) {0} {1})", args[0], args[1]),
        "max" => format!("(ite (>= {0} {1}) {0} {1})", args[0], args[1]),
        "mux" => format!("(ite {} {} {})", args[0], args[1], args[2]),
        function if UNINTERPRETED.contains(&function) => apply(function),
        constant => literal(constant, scalar),
    }
}

/// A constant as an SMT-LIB literal: `true`, a numeral or a decimal, or the negation of one. `zero`
/// is the zero of its wire.
fn literal(constant: &str, scalar: Scalar) -> String {
    let constant = if constant == "zero" { "0" } else { constant };
    match (scalar, constant) {
        (Scalar::Truth, "true") => "true".to_owned(),
        (Scalar::Truth, _) => "false".to_owned(),
        (Scalar::Integer(_), integer) => match integer.strip_prefix('-') {
            Some(magnitude) => format!("(- {magnitude})"),
            None => integer.to_owned(),
        },
        (Scalar::Number, number) => {
            let value: f64 = number.parse().unwrap_or_else(|_| panic!("a numeric constant, not `{number}`"));
            let decimal = format!("{}", value.abs());
            let decimal = if decimal.contains('.') { decimal } else { format!("{decimal}.0") };
            if value < 0.0 { format!("(- {decimal})") } else { decimal }
        }
    }
}
