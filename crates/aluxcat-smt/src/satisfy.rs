use crate::SmtExt as _;
use alux_ext::ext;
use aluxcat_circuit::{Graph, Scalar};
use anyhow::{Context as _, Result, bail};
use std::io::Write as _;
use std::process::{Command, Stdio};

/// An SMT solver: SMT-LIB in, the solver's answer out.
pub trait Solver {
    /// Runs `script` and answers what the solver printed.
    ///
    /// # Errors
    ///
    /// When the solver cannot be run.
    fn run(&self, script: &str) -> Result<String>;
}

impl<F> Solver for F
where
    F: Fn(&str) -> Result<String>,
{
    fn run(&self, script: &str) -> Result<String> {
        self(script)
    }
}

/// A solver run as a program reading SMT-LIB on its standard input, as `z3 -in` does.
#[derive(Clone, Debug)]
pub struct Process {
    /// The program.
    pub program: String,
    /// Its arguments.
    pub args: Vec<String>,
}

impl Process {
    /// `z3 -in`.
    pub fn z3() -> Self {
        Self { program: "z3".to_owned(), args: vec!["-in".to_owned()] }
    }
}

impl Solver for Process {
    fn run(&self, script: &str) -> Result<String> {
        let mut child = Command::new(&self.program)
            .args(&self.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .with_context(|| format!("running `{}`", self.program))?;
        child.stdin.take().context("the solver's input")?.write_all(script.as_bytes())?;
        let output = child.wait_with_output()?;
        Ok(String::from_utf8(output.stdout)?)
    }
}

/// A value a solver chose for an input wire.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    /// A number.
    Number(f64),
    /// An integer.
    Integer(i128),
    /// A truth value.
    Truth(bool),
}

/// Solving a predicate for its inputs, concat's `satisfy`.
#[ext(name = SatisfyExt)]
pub impl Graph {
    /// The SMT-LIB script asking for inputs that make the circuit's one truth-valued output hold.
    ///
    /// # Errors
    ///
    /// When the circuit holds a register, or does not answer one truth value.
    fn satisfy_script(&self) -> Result<String> {
        let outputs = output_scalars(self);
        if outputs != [Scalar::Truth] {
            bail!("a predicate answers one truth value, not {outputs:?}");
        }
        let inputs = input_scalars(self).len();
        let wanted = (0..inputs).map(|i| format!("i{i}")).collect::<Vec<_>>().join(" ");
        Ok(format!("{}(assert o0)\n(check-sat)\n(get-value ({}))\n", self.smt()?, wanted))
    }

    /// Inputs for which the predicate holds, by `solver`, or `None` when none do.
    ///
    /// # Errors
    ///
    /// When the script cannot be written, the solver cannot be run, or its answer cannot be read.
    fn satisfy(&self, solver: &impl Solver) -> Result<Option<Vec<Value>>> {
        let answer = solver.run(&self.satisfy_script()?)?;
        let mut tokens = answer.split_whitespace();
        match tokens.next() {
            Some("unsat") => return Ok(None),
            Some("sat") => {}
            other => bail!("the solver answered {other:?}, not sat or unsat"),
        }
        let rest: String = answer.trim_start().strip_prefix("sat").unwrap_or_default().to_owned();
        let values = Sexp::parse(&rest)?;
        let Sexp::List(pairs) = values else { bail!("the values are a list, not {values:?}") };
        let scalars = input_scalars(self);
        let mut chosen = Vec::with_capacity(scalars.len());
        for (i, scalar) in scalars.iter().enumerate() {
            let name = format!("i{i}");
            let value = pairs
                .iter()
                .find_map(|pair| match pair {
                    Sexp::List(items) if matches!(items.first(), Some(Sexp::Atom(n)) if *n == name) => items.get(1),
                    _ => None,
                })
                .with_context(|| format!("no value for {name}"))?;
            chosen.push(match scalar {
                Scalar::Number => Value::Number(value.number()?),
                Scalar::Integer(_) => Value::Integer(value.integer()?),
                Scalar::Truth => Value::Truth(value.truth()?),
            });
        }
        Ok(Some(chosen))
    }
}

/// What the circuit's input wires carry.
fn input_scalars(graph: &Graph) -> Vec<Scalar> {
    let scalars = graph.scalars();
    graph.nodes().iter().position(|node| node.label == "In").map(|i| scalars[i].clone()).unwrap_or_default()
}

/// What the circuit's output wires carry.
fn output_scalars(graph: &Graph) -> Vec<Scalar> {
    let scalars = graph.scalars();
    let out = graph.nodes().iter().find(|node| node.label == "Out");
    out.map(|node| node.inputs.iter().map(|port| scalars[port.node][port.output]).collect()).unwrap_or_default()
}

/// An S-expression of a solver's answer.
#[derive(Clone, Debug, PartialEq)]
enum Sexp {
    Atom(String),
    List(Vec<Sexp>),
}

impl Sexp {
    fn parse(text: &str) -> Result<Sexp> {
        let spaced = text.replace('(', " ( ").replace(')', " ) ");
        let mut tokens = spaced.split_whitespace();
        let sexp = Sexp::read(&mut tokens)?;
        Ok(sexp)
    }

    fn read<'a>(tokens: &mut impl Iterator<Item = &'a str>) -> Result<Sexp> {
        match tokens.next() {
            Some("(") => {
                let mut items = Vec::new();
                loop {
                    match Sexp::read(tokens) {
                        Ok(item) => items.push(item),
                        Err(end) if end.to_string() == ")" => return Ok(Sexp::List(items)),
                        Err(other) => return Err(other),
                    }
                }
            }
            Some(")") => bail!(")"),
            Some(atom) => Ok(Sexp::Atom(atom.to_owned())),
            None => bail!("the answer ends early"),
        }
    }

    /// A real as a solver writes it: `1.5`, `(- 2.0)`, `(/ 1.0 3.0)`.
    fn number(&self) -> Result<f64> {
        match self {
            Sexp::Atom(atom) => Ok(atom.parse()?),
            Sexp::List(items) => match items.as_slice() {
                [Sexp::Atom(op), a] if op == "-" => Ok(-a.number()?),
                [Sexp::Atom(op), a, b] if op == "/" => Ok(a.number()? / b.number()?),
                _ => bail!("not a real: {self:?}"),
            },
        }
    }

    /// An integer as a solver writes it: `3`, `(- 3)`.
    fn integer(&self) -> Result<i128> {
        match self {
            Sexp::Atom(atom) => Ok(atom.parse()?),
            Sexp::List(items) => match items.as_slice() {
                [Sexp::Atom(op), a] if op == "-" => Ok(-a.integer()?),
                _ => bail!("not an integer: {self:?}"),
            },
        }
    }

    fn truth(&self) -> Result<bool> {
        match self {
            Sexp::Atom(atom) if atom == "true" => Ok(true),
            Sexp::Atom(atom) if atom == "false" => Ok(false),
            _ => bail!("not a truth value: {self:?}"),
        }
    }
}
