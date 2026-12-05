# aluxcat-stack

`StackCat` interprets the categorical vocabulary as programs of a stack machine, concat's `StackVM`. A morphism from `A` to `B` replaces an `A` on top of the stack by a `B` and leaves the rest of the stack as it was, so composition is concatenation and every combinator is a few instructions around its parts.

| Operation | Instructions |
|---|---|
| `id` | none |
| `g ∘ f` | `f`, then `g` |
| `exl`, `exr` | `exl`, `exr` |
| `f △ g` | `dup; f; swap; g; pair` |
| `it`, `const b` | `pop; push ()`, `pop; push b` |
| `inl`, `inr` | `inl`, `inr` |
| `f ▽ g` | a branch: `f` on the left, `g` on the right |
| `distl`, `distr` | `distl`, `distr` |
| `at i` | `at i` |
| `[f₀, …]` | `dup; fᵢ; swap` for each, then `pop; gather N` |
| `curry f`, `apply` | `curry` holding `f`'s code, which captures the input as a function value; `apply`, which runs it on the captured value and the argument |
| `repr`, `abst` | none: a struct is on the stack as its fields, an enum as its alternative |
| a primitive | its operation on the top value |

```rust ignore
#[cat]
fn magnitude(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

StackCat.magnitude().to_string();                   // dup, …, add, sqrt
StackCat.denote(&StackCat.magnitude(), (3.0, 4.0)); // 5.0
```

Values on the stack are `Value`s, and `Stacked` takes a Rust value to one and back: `()`, `bool`, `i64`, `f64`, pairs, `Sum2`, and arrays. A struct or an enum is `Stacked` as its representation is.
