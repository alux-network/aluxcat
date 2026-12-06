# aluxcat-deep

A small neural network, after concat's `Deep`: two layers stated as `#[cat]` functions over arrays, an affine map through ReLU (`affRelu`) and an affine readout (`affine`), composed as `lr2`. Its squared error is differentiated in reverse mode and descended with `aluxcat-ad`'s `chase_l`, fitting `y = |x₀ − x₁|`, which no single affine map can.

Run it with `cargo run -p aluxcat-deep`: the loss falls from about 15 to about 1e-4 in 2000 steps.

## The loss is 1. Which way should the parameters move?

A learner that may only ask for loss values, and a learner that also gets the derivative, see the same program. Before comparing how well they learn, ask which distinctions each can make from the answers it has received.

### One value cannot say which way is downhill

The first act is in [`aluxcat-regression`](../aluxcat-regression): the squared error of the line with weight 0, read at input 0, as a function of its bias `b`, against a target `t` the learner never sees. Both runs start at `b = 0`.

```sh
cargo run -p aluxcat-regression --example loss_witness
```

| Hidden target | Loss at 0 | Loss at −¼ | Loss at +¼ | Bias derivative from probes | Bias derivative from AD |
|---:|---:|---:|---:|---:|---:|
| +1 | 1 | 1.5625 | 0.5625 | −2 | −2 |
| −1 | 1 | 0.5625 | 1.5625 | +2 | +2 |

Both targets give the loss 1 and opposite derivatives. With `R(t) = L_t(0)` and `F(t) = L′_t(0)` there is no `k` with `F = k ∘ R`, so no rule from the first loss alone picks the direction. Two more queries do: `(L_t(b + h) − L_t(b − h)) / 2h = 2(b − t)` for every `h ≠ 0`, the same number `Ad<Dual<FnCat>>` reads from one backward pass of the same `sq_err`.

### What another two evaluations buy

The second act asks the same question of the network here: 13 parameters, the 25 grid samples, summed squared error. The parameters are frozen at one point, [`START`](src/data.rs) with 0.013 added to each hidden bias, so every hidden preactivation on the grid sits at least 0.013 from the ReLU kink (`START` has one exactly at 0, where reverse mode follows one branch and a two-sided probe sees both).

The learner gets only a function from parameters to the scalar loss, `err_sqr` read in `FnCat` ([`value_loss`](src/probe.rs)). The reference gradient `g` is the same `err_sqr` read in `Ad<Dual<FnCat>>` ([`loss`](src/train.rs)), and the two losses agree to 1e-12. Scoring an estimate against `g` belongs to the evaluator, never the learner.

Each query pair along a direction `u` of 13 independent ±1 signs gives one observation `(u, b)`, `b = (L(p + hu) − L(p − hu)) / 2h` with `h = 1e-4` ([`observe`](src/probe.rs)). Each seed collects its observations once, and two estimators read the same prefix of `m` of them, `2m` loss evaluations, with no further query ([`estimate.rs`](src/estimate.rs)). With the directions as the rows of `U` and the slopes as `b`:

- **averaging**: `Uᵀb / m`, unbiased for sign directions because `E[uuᵀ] = I`;
- **least squares**: the minimum-norm minimizer of `‖Uz − b‖₂`, through the singular value decomposition of `U` with cutoff `ε · max(m, n) · σ_max`. With exact slopes `b = Ug`, full column rank recovers `g`; at deficient rank the observations leave the null space undetermined and the estimate takes no component there.

The coordinate control asks along each parameter in turn: 26 evaluations, one finite difference per parameter. The budget `m = 13` gives the random designs the same 26.

```sh
cargo run --release -p aluxcat-deep --example loss_probes -- --svg loss_probes.svg
```

![Relative error to the reverse-mode gradient against full-dataset loss evaluations, averaging and least squares over the same observations](loss_probes.svg)

Relative error `‖ĝ − g‖ / ‖g‖` against full-dataset loss evaluations, both on log axes, at the point above, radius 1e-4, 25 samples, 32 seeds (`SplitMix64(0..32)`): per-seed points, the interquartile band and the median of each estimator over the same observations, and the coordinate control. No probe crossed an activation boundary. Medians are over all 32 seeds, deficient designs included.

| Evaluations | Full column rank | Averaging | Least squares | Cosine, averaging |
|---:|---:|---:|---:|---:|
| 2 | 0/32 | 3.09 | 0.970 | 0.245 |
| 16 | 0/32 | 1.16 | 0.614 | 0.604 |
| 26 | 24/32 | 0.918 | 1.01e-7 | 0.734 |
| 32 | 32/32 | 0.853 | 3.43e-8 | 0.777 |
| 256 | 32/32 | 0.278 | 1.35e-8 | 0.965 |
| 26, coordinates | | | 1.05e-12 | 1.000000 |

At 26 evaluations eight random designs have rank 12, and the worst least-squares error among them is 0.323. At 32 all designs have rank 13, the median condition number is 9.96, and least-squares error ranges from 1.43e-8 to 2.52e-7. Averaging is still 28% off after 256 evaluations, while its cosine reaches 0.965: a direction close to the gradient's can hide a large error in magnitude.

On this network point the average discards directional information that least squares recovers from the same measurements. Once the directions span the parameters, the random observations determine the gradient as well as the coordinate ones do, up to the finite-difference error of the radius.

The example prints one CSV row per estimator, seed and budget to stdout (estimator, seed, direction count, evaluation count, radius, reference loss, cosine, relative error, numerical rank, condition number or `deficient`, activation crossings), and the summary to stderr. It counts the oracle's actual calls and checks that the second estimator asks none. A seed reproduces its rows.
