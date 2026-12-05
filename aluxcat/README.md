# aluxcat

`aluxcat` is the one dependency a program converted by `#[cat]` needs: the attribute, every category algebra, and every interpreter, each as a module. `aluxcat::cat` names the crates its expansion uses through `aluxcat`, so they need not be dependencies of the caller.

```rust
use aluxcat::cat;
use aluxcat::category::Denote as _;
use aluxcat::circuit::CircuitCat;
use aluxcat::function::FnCat;

#[cat]
fn magnitude(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

assert_eq!(FnCat.denote(&FnCat.magnitude(), (3.0, 4.0)), 5.0);
assert_eq!(CircuitCat.magnitude().graph().nodes().len(), 6);
```

| Module | Crate |
|---|---|
| `category`, `num`, `rep`, `linear`, `array`, `traced` | the algebras: [`aluxcat-category`](../aluxcat-category), [`aluxcat-num`](../aluxcat-num), [`aluxcat-rep`](../aluxcat-rep), [`aluxcat-linear`](../aluxcat-linear), [`aluxcat-array`](../aluxcat-array), [`aluxcat-traced`](../aluxcat-traced) |
| `function`, `term`, `circuit`, `ad`, `interval`, `incremental`, `mealy` | the interpreters in [`crates/`](../crates) |
| `glsl`, `smt`, `verilog` | a circuit written as code |
| `alux_ext` | the extensions `#[cat]` states its terms as |

A `#[cat]` struct or enum also derives `alux_shape::Shape`, whose expansion names `alux_shape` itself, so a program with one depends on `alux-shape` too.
