# aluxcat-both

`BothCat<K, L>` interprets each morphism in two categories at once, their product: a morphism is a `Both` of `K`'s and `L`'s, and every operation is both's. `Denote` reads the first.

With `aluxcat-matrix` and `aluxcat-circuit` it is concat's `LC`: a linear map as its matrix and as its circuit. As the linear maps of `aluxcat-ad`, `Ad<BothCat<MatrixCat, CircuitCat>>` answers a function's derivative at a point as its Jacobian and as the circuit that computes it.

```rust ignore
let Both(jacobian, circuit) = Ad(BothCat(MatrixCat, CircuitCat)).magnitude().derivative((3.0, 4.0));
jacobian.rows();          // [[0.6, 0.8]]
circuit.graph().dot();    // 0.6 × dx + 0.8 × dy
```
