# aluxcat-smt

`aluxcat-smt` writes a circuit from [`aluxcat-circuit`](../aluxcat-circuit) as SMT-LIB 2 definitions, so a solver can reason about a `#[cat]` function: concat's SMT target, read from the circuit graph.

```rust
use aluxcat_circuit::CircuitCat;
use aluxcat_category::cat;
use aluxcat_smt::SmtExt as _;

#[cat]
fn clamp(x: f64, low: f64, high: f64) -> f64 {
    x.max(low).min(high)
}

let smt = CircuitCat.clamp().graph().smt().unwrap();
assert!(smt.contains("(define-fun n1 () Real (ite (>= i0 i1) i0 i1))"));
// Ask a solver whether the result can leave [low, high] when low ≤ high:
// (assert (<= i1 i2)) (assert (or (< o0 i1) (> o0 i2))) (check-sat) ; unsat
```

| Circuit | SMT-LIB |
|---|---|
| an input wire | `(declare-const i0 Real)` |
| a component | `(define-fun n3 () Real (+ n1 n2))`, so a shared component is defined once |
| an output wire | `(define-fun o0 () Real n3)` |
| a number, an integer, a truth value | `Real`, `Int`, `Bool`, as `Graph::scalars` infers them |
| `quot`, `rem`, `convert` | truncating division over `div` and `abs`, its remainder, `to_real` and `to_int` |
| `mux`, `min`, `max` | `ite` |
| `exp`, `log`, `sqrt`, `sin`, `cos` | declared once and left uninterpreted, so a conclusion holds whatever they compute |

A register holds state between steps, which one SMT step does not, so a circuit holding one answers `Stateful`.

Integers are unbounded `Int`, so what a solver concludes about them holds while they do not overflow.

## Satisfy

`satisfy`, concat's, asks a solver for inputs that make a predicate hold: a circuit answering one truth value. `satisfy_script` is the SMT definitions with `(assert o0)`, `(check-sat)`, and `(get-value (i0 …))`, and `satisfy` runs it through a `Solver` and reads the values back, or `None` on `unsat`. `Process::z3()` runs `z3 -in`; any `Fn(&str) -> Result<String>` is a solver too.

```rust ignore
#[cat]
fn root(x: f64) -> bool {
    x * x == 2.25 && x < 0.0
}

CircuitCat.root().graph().satisfy(&Process::z3())?; // Some([Number(-1.5)])
```
