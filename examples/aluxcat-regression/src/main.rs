//! Fits a line to points by gradient descent, with the model stated once as `#[cat]` functions:
//! run, written down, drawn as a circuit, and differentiated, from the same source.

mod fit;
mod model;

use aluxcat_category::Denote as _;
use aluxcat_circuit::CircuitCat;
use aluxcat_fn::FnCat;
use aluxcat_term::TermCat;
use model::{Line, SqErrCat as _, sq_err};

/// Points on `y = 2x + 1`.
const POINTS: [(f64, f64); 5] = [(-2.0, -3.0), (-1.0, -1.0), (0.0, 1.0), (1.0, 3.0), (3.0, 7.0)];

fn main() {
    let (line, x, y) = (Line { w: 0.5, b: -1.0 }, 3.0, 7.0);

    println!("== run: the squared error of {line:?} at ({x}, {y})");
    println!("plain Rust: {}", sq_err(line, x, y));
    println!("FnCat:      {}", FnCat.denote(&FnCat.sq_err(), (line, (x, y))));

    println!("\n== written down: TermCat");
    println!("{}", TermCat.sq_err());

    println!("\n== drawn: CircuitCat as Graphviz dot");
    println!("{}", CircuitCat.sq_err().graph().dot());

    println!("\n== fitted: gradient descent, gradients from Ad<Dual<FnCat>>");
    for (step, at) in fit::descend(&POINTS, 0.02, 41).iter().enumerate().step_by(5) {
        println!("step {step:>2}: loss {:>12.8}, w {:.6}, b {:.6}", at.loss, at.line.w, at.line.b);
    }
}
