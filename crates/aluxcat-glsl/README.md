# aluxcat-glsl

`aluxcat-glsl` writes a circuit from [`aluxcat-circuit`](../aluxcat-circuit) as a GLSL function, after concat's GLSL backend, which also writes from its circuit graph. Any `#[cat]` function over numbers and truth values becomes a shader function:

```rust
use aluxcat_circuit::CircuitCat;
use aluxcat_glsl::GlslExt as _;
use aluxcat_category::cat;

#[cat]
fn magnitude(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

let glsl = CircuitCat.magnitude().graph().glsl("magnitude").unwrap();
assert!(glsl.starts_with("void magnitude(in float i0, in float i1, out float o0) {"));
assert!(glsl.contains("float n4 = sqrt(n3);"));
```

| Circuit | GLSL |
|---|---|
| an input wire | an `in` parameter, `i0`, `i1`, … |
| an output wire | an `out` parameter, `o0`, `o1`, …, assigned last |
| a component | one statement, `float n3 = n1 + n2;`, so a shared component is computed once |
| a number, an integer, a truth value | `float`, `int` or `uint`, `bool`, as `Graph::scalars` infers them |
| `quot`, `rem`, `convert` | `/`, `%`, and a constructor, `float(n)` |
| `mux` | `tag ? right : left` |
| `exp`, `log`, `sqrt`, `sin`, `cos`, `min`, `max` | the GLSL built-in of that name |
| `⊕` | `^^` |

A register holds state between steps, which a GLSL function does not, so a circuit holding one answers `Stateful`.

GLSL integers are 32 bits, so wider Rust integers are narrowed, and `%` of a negative operand is undefined in GLSL.
