# aluxcat-distribution

`DistCat` interprets the categorical vocabulary as probabilistic functions, concat's `Distribution`: a morphism from `A` to `B` answers each input with a finite distribution of outputs. It is the Kleisli category of finite distributions.

| Operation | Distribution |
|---|---|
| a primitive, `const b` | its value, with certainty |
| `g ∘ f` | `g` on each outcome of `f`, the probabilities multiplied |
| `f △ g`, `[f₀, …]` | the morphisms sampled independently |
| `f ▽ g` | `f` or `g`, by the alternative |

`bernoulli(p)` and `uniform(outcomes)` introduce chance, and a `#[cat]` function composed after them answers the distribution of its result.

```rust ignore
#[cat]
fn sum_of(a: f64, b: f64) -> f64 {
    a + b
}

let die = || DistCat.uniform::<(), f64>((1..=6).map(f64::from).collect());
let total = DistCat.compose(DistCat.sum_of(), DistCat.fork(die(), die()));
total.probability((), |&t| t == 7.0); // 1/6
total.expectation(());                // 7
```

`run` merges equal outcomes, `probability` measures an event, and `expectation` is the mean of a numeric outcome.
