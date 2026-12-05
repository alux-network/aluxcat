# aluxcat-matrix

`MatrixCat` interprets the categorical vocabulary as linear maps written as matrices, concat's `L`. An object is a value laid out as a vector of `f64` scalars (`Vector`: `f64`, `()`, pairs, arrays), and a morphism from `A` to `B` is a `B::DIM × A::DIM` matrix.

| Operation | Matrix |
|---|---|
| `id` | `I` |
| `g ∘ f` | `g · f` |
| `exl`, `exr` | `[I 0]`, `[0 I]` |
| `f △ g` | `f` above `g` |
| `it` | no rows |
| `zero` | `0` |
| `scale s` | `[s]` |
| `jam` | `[I I]` |

As the linear maps of [`aluxcat-ad`](../aluxcat-ad), `Ad<MatrixCat>` answers a function's Jacobian at a point, and its `transpose` is the reverse-mode derivative.

```rust ignore
let d = Ad(MatrixCat).magnitude().derivative((3.0, 4.0));
d.rows();            // [[0.6, 0.8]]
d.transpose().rows(); // [[0.6], [0.8]]
```

`Denote` applies the matrix to the scalars of a value.
