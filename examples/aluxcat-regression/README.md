# aluxcat-regression

Fits a line to points by gradient descent. The model is two ordinary Rust functions marked `#[cat]` in `src/model.rs`, a `Line` struct and two functions, `predict` and `sq_err`, with `sq_err` calling `predict`, and everything else is that one source read by different categories:

| Category | What `sq_err` becomes |
|---|---|
| plain Rust | the function itself |
| `FnCat` | the same function, as a morphism |
| `TermCat` | its term, printed |
| `CircuitCat` | a circuit of five components, as Graphviz dot: the line travels on its two coefficients' wires |
| `Ad<Dual<FnCat>>` | its value and reverse-mode gradient, which comes back as a `Line` for the descent in `src/fit.rs` to step along |

```sh
cargo run -p aluxcat-regression
cargo run -p aluxcat-regression | sed -n '/^digraph/,/^}/p' | dot -Tsvg > sq_err.svg
```

`cargo run -p aluxcat-regression --example loss_witness` prints the witness that one loss value cannot say which way the bias should move, and two more queries can: the first act of [the loss experiment](../aluxcat-deep/README.md#the-loss-is-1-which-way-should-the-parameters-move).
