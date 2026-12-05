# aluxcat-choice

`ChoiceCat` interprets the categorical vocabulary as functions with parameters left to choose, concat's `Choice`. A morphism from `A` to `B` is a function of its input and of a number of parameters it states but does not fix. Every primitive has none; `choose` introduces some, and composition, forks, joins, and tabulations hold the parameters of all their parts, the first part's first.

`Choice::fit` chooses them, as concat's `RegressChoice` does: gradient descent on a loss summed over samples, the gradient by central differences.

```rust ignore
let line = ChoiceCat.choose(2, |p: &[f64], x: f64| p[0] * x + p[1]);
let model = ChoiceCat.compose(ChoiceCat.relu(), line);           // two parameters, still unchosen
let p = model.fit(&samples, |got, want| (got - want).powi(2), vec![0.5, 0.0], 0.01, 2_000);
model.call(&p, 3.0);
```
