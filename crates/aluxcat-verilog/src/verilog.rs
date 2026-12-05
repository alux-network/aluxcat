use alux_ext::ext;
use aluxcat_circuit::{Graph, Port, Scalar, Width};

/// A circuit written as SystemVerilog.
#[ext(name = VerilogExt)]
pub impl Graph {
    /// The SystemVerilog module `name`: an input per input wire, `i0`, `i1`, …, an output per output
    /// wire, `o0`, `o1`, …, a continuous assignment per component, and, for a circuit holding
    /// registers, a `clk` input on whose rising edge each register takes what is wired into it.
    ///
    /// Integers are `logic` vectors of their width, signed as their type is, so integer circuits
    /// synthesize and wrap as Rust's wrapping arithmetic does. Numbers are `real` and truth values
    /// `logic`, so the module simulates the circuit exactly; the elementary functions are the
    /// simulator's `$exp`, `$ln`, `$sqrt`, `$sin`, and `$cos`.
    fn verilog(&self, name: &str) -> String {
        module(self, name, None).expect("every component has a `real` form")
    }

    /// The SystemVerilog module `name` as [`verilog`](VerilogExt::verilog) writes it, with numbers in
    /// `fixed` point instead of `real`, so the whole circuit synthesizes: a number is a signed vector
    /// of `fixed.bits()` bits holding it times `2^fixed.fraction`, rounded. Products and quotients are
    /// computed at twice the width and shifted back.
    ///
    /// # Errors
    ///
    /// [`Unsupported`] for a component with no fixed-point form: the elementary functions.
    fn verilog_fixed(&self, name: &str, fixed: Fixed) -> Result<String, Unsupported> {
        module(self, name, Some(fixed))
    }
}

/// A fixed-point format: `integer` bits before the point, sign included, and `fraction` after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fixed {
    /// The bits before the point, the sign among them.
    pub integer: u32,
    /// The bits after the point.
    pub fraction: u32,
}

impl Fixed {
    /// The whole width.
    pub fn bits(self) -> u32 {
        self.integer + self.fraction
    }
}

/// A component with no fixed-point form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unsupported(pub String);

impl core::fmt::Display for Unsupported {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "`{}` has no fixed-point form", self.0)
    }
}

impl core::error::Error for Unsupported {}

/// The module, numbers in `real` or in `fixed` point.
fn module(this: &Graph, name: &str, fixed: Option<Fixed>) -> Result<String, Unsupported> {
    let scalars = this.scalars();
    let ty = |scalar: Scalar| match (scalar, fixed) {
        (Scalar::Number, Some(fixed)) => format!("logic signed [{}:0]", fixed.bits() - 1),
        (Scalar::Number, None) => "real".to_owned(),
        (Scalar::Integer(Width { bits, signed }), _) => {
            format!("logic {}[{}:0]", if signed { "signed " } else { "" }, bits - 1)
        }
        (Scalar::Truth, _) => "logic".to_owned(),
    };
    let wire = |port: &Port| this.wire_name(*port);
    let mut ports = Vec::new();
    let mut declarations = Vec::new();
    let mut assignments = Vec::new();
    let mut clocked = Vec::new();
    for (index, node) in this.nodes().iter().enumerate() {
        let args: Vec<String> = node.inputs.iter().map(wire).collect();
        let label = node.label.as_str();
        if label == "In" {
            for (output, scalar) in scalars[index].iter().enumerate() {
                ports.push(format!("input {} i{output}", ty(*scalar)));
            }
            continue;
        }
        if label == "Out" {
            for (k, port) in node.inputs.iter().enumerate() {
                ports.push(format!("output {} o{k}", ty(scalars[port.node][port.output])));
                assignments.push(format!("assign o{k} = {};", wire(port)));
            }
            continue;
        }
        if let Some(initial) = label.strip_prefix("state ").or_else(|| label.strip_prefix("delay ")) {
            let initials = initials(initial);
            for (output, scalar) in scalars[index].iter().enumerate() {
                let held = this.wire_name(Port { node: index, output });
                let start = literal(initials.get(output).map_or("0", String::as_str), *scalar, fixed);
                declarations.push(format!("{} {held} = {start};", ty(*scalar)));
                clocked.push(format!("{held} <= {};", args[output]));
            }
            continue;
        }
        for (output, scalar) in scalars[index].iter().enumerate() {
            let named = this.wire_name(Port { node: index, output });
            declarations.push(format!("{} {named};", ty(*scalar)));
            let from = node.inputs.first().map(|port| scalars[port.node][port.output]);
            let value = match fixed {
                Some(fixed) => fixed_expression(label, &args, *scalar, from, fixed)?,
                None => expression(label, &args, *scalar, from),
            };
            assignments.push(format!("assign {named} = {value};"));
        }
    }
    if !clocked.is_empty() {
        ports.insert(0, "input logic clk".to_owned());
    }
    let indented =
        |lines: &[String], by: &str| lines.iter().flat_map(|line| [by, line.as_str(), "\n"]).collect::<String>();
    let mut module = format!("module {name}({});\n", ports.join(", "));
    module.push_str(&indented(&declarations, "    "));
    module.push_str(&indented(&assignments, "    "));
    if !clocked.is_empty() {
        module.push_str("    always_ff @(posedge clk) begin\n");
        module.push_str(&indented(&clocked, "        "));
        module.push_str("    end\n");
    }
    module.push_str("endmodule\n");
    Ok(module)
}

/// A register's initial value, one scalar per output: `0`, or `(0, 1.5)` for a pair.
fn initials(initial: &str) -> Vec<String> {
    initial.split([',', '(', ')']).map(str::trim).filter(|part| !part.is_empty()).map(str::to_owned).collect()
}

/// The SystemVerilog expression a component computes from its arguments; `from` is what its first
/// input carries.
fn expression(label: &str, args: &[String], scalar: Scalar, from: Option<Scalar>) -> String {
    let infix = |op: &str| format!("{} {op} {}", args[0], args[1]);
    let call = |function: &str| format!("{function}({})", args.join(", "));
    match label {
        "¬" => format!("!{}", args[0]),
        "∧" => infix("&&"),
        "∨" => infix("||"),
        "⊕" => infix("^"),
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
        _ if label.starts_with("as ") => match (from, scalar) {
            (Some(Scalar::Number), Scalar::Number) => args[0].clone(),
            (_, Scalar::Number) => format!("$itor({})", args[0]),
            (Some(Scalar::Number), Scalar::Integer(Width { bits, signed })) => {
                let cast = if signed { "$signed" } else { "$unsigned" };
                format!("{cast}({bits}'($rtoi({})))", args[0])
            }
            (_, Scalar::Integer(Width { bits, signed })) => {
                let cast = if signed { "$signed" } else { "$unsigned" };
                format!("{cast}({bits}'({}))", args[0])
            }
            (_, Scalar::Truth) => format!("({} != 0)", args[0]),
        },
        "recip" => format!("1.0 / {}", args[0]),
        "exp" => call("$exp"),
        "log" => call("$ln"),
        "sqrt" => call("$sqrt"),
        "sin" => call("$sin"),
        "cos" => call("$cos"),
        "floor" => call("$floor"),
        "ceil" => call("$ceil"),
        "trunc" => format!("({0} < 0.0 ? $ceil({0}) : $floor({0}))", args[0]),
        "min" => format!("({0} < {1} ? {0} : {1})", args[0], args[1]),
        "max" => format!("({0} > {1} ? {0} : {1})", args[0], args[1]),
        "mux" => format!("{} ? {} : {}", args[0], args[1], args[2]),
        constant => literal(constant, scalar, None),
    }
}

/// A constant as a SystemVerilog literal: `1'b1`, a sized integer, or a `real` with a decimal point.
/// `zero` is the zero of its wire.
fn literal(constant: &str, scalar: Scalar, fixed: Option<Fixed>) -> String {
    let constant = if constant == "zero" { "0" } else { constant };
    match (scalar, constant) {
        (Scalar::Truth, "true") => "1'b1".to_owned(),
        (Scalar::Truth, _) => "1'b0".to_owned(),
        (Scalar::Integer(Width { bits, signed }), integer) => {
            let s = if signed { "s" } else { "" };
            match integer.strip_prefix('-') {
                Some(magnitude) => format!("-{bits}'{s}d{magnitude}"),
                None => format!("{bits}'{s}d{integer}"),
            }
        }
        (Scalar::Number, number) if fixed.is_some() => {
            let fixed = fixed.expect("a fixed-point format");
            let value: f64 = number.parse().unwrap_or_else(|_| panic!("a numeric constant, not `{number}`"));
            #[allow(clippy::cast_possible_truncation)]
            let scaled = (value * f64::from(fixed.fraction).exp2()).round() as i64;
            let bits = fixed.bits();
            if scaled < 0 { format!("-{bits}'sd{}", scaled.unsigned_abs()) } else { format!("{bits}'sd{scaled}") }
        }
        (Scalar::Number, number) => {
            let value: f64 = number.parse().unwrap_or_else(|_| panic!("a numeric constant, not `{number}`"));
            let written = format!("{value:?}");
            if written.contains(['.', 'e']) { written } else { format!("{written}.0") }
        }
    }
}

/// The SystemVerilog expression a component computes in fixed point. Components on integers and
/// truth values are as `expression` writes them.
fn fixed_expression(
    label: &str,
    args: &[String],
    scalar: Scalar,
    from: Option<Scalar>,
    fixed: Fixed,
) -> Result<String, Unsupported> {
    let (w, f) = (fixed.bits(), fixed.fraction);
    let wide = |x: &str| format!("{}'({x})", 2 * w);
    Ok(match label {
        "exp" | "log" | "sqrt" | "sin" | "cos" => return Err(Unsupported(label.to_owned())),
        "×" if scalar == Scalar::Number => format!("{w}'(({} * {}) >>> {f})", wide(&args[0]), wide(&args[1])),
        "÷" if scalar == Scalar::Number => format!("{w}'(({} <<< {f}) / {})", wide(&args[0]), wide(&args[1])),
        "recip" => format!("{w}'(({}'sd1 <<< {}) / {})", 2 * w, 2 * f, wide(&args[0])),
        "floor" => format!("(({} >>> {f}) <<< {f})", args[0]),
        "ceil" => format!("-((-{} >>> {f}) <<< {f})", args[0]),
        "trunc" => format!("({0} < 0 ? -((-{0} >>> {f}) <<< {f}) : (({0} >>> {f}) <<< {f}))", args[0]),
        _ if label.starts_with("as ") => match (from, scalar) {
            (Some(Scalar::Number), Scalar::Number) => args[0].clone(),
            (_, Scalar::Number) => format!("({w}'(signed'({})) <<< {f})", args[0]),
            (Some(Scalar::Number), Scalar::Integer(Width { bits, signed })) => {
                let cast = if signed { "$signed" } else { "$unsigned" };
                format!("{cast}({bits}'({0} < 0 ? -(-{0} >>> {f}) : ({0} >>> {f})))", args[0])
            }
            _ => expression(label, args, scalar, from),
        },
        _ if args.is_empty() && scalar == Scalar::Number => literal(label, scalar, Some(fixed)),
        _ => expression(label, args, scalar, from),
    })
}
