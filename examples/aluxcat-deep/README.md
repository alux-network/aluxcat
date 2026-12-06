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

The learner gets only a function from parameters to the scalar loss, `err_sqr` read in `FnCat` ([`value_loss`](src/probe.rs)). The reference gradient `g` is the same `err_sqr` read in `Ad<Dual<FnCat>>` ([`loss`](src/train.rs)), and the two losses agree to 1e-12. Each query pair along a direction `u` of 13 independent ±1 signs gives one directional slope, and the running estimate after `m` pairs is

```text
ĝₘ = (1/m) Σᵢ (L(p + h uᵢ) − L(p − h uᵢ)) / 2h · uᵢ,   h = 1e-4,   E[uuᵀ] = I
```

The coordinate control asks along each parameter in turn: 26 queries, one finite difference per parameter.

```sh
cargo run --release -p aluxcat-deep --example loss_probes -- --svg loss_probes.svg
```

![Cosine to the reverse-mode gradient against full-dataset loss evaluations](loss_probes.svg)

Cosine of `ĝₘ` to `g` against full-dataset loss evaluations (`2m`), at the point above, radius 1e-4, 25 samples, 32 seeds (`SplitMix64(0..32)`, each seed's direction prefix reused across budgets): per-seed points, the interquartile band and the median. No probe crossed an activation boundary and no cosine was undefined.

| Evaluations | Cosine, median [IQR] | Relative error, median [IQR] |
|---:|---|---|
| 2 | 0.245 [0.137, 0.347] | 3.09 [1.92, 4.27] |
| 8 | 0.498 [0.435, 0.553] | 1.56 [1.42, 2.00] |
| 32 | 0.777 [0.715, 0.825] | 0.85 [0.75, 0.95] |
| 128 | 0.918 [0.900, 0.948] | 0.43 [0.39, 0.48] |
| 256 | 0.965 [0.949, 0.971] | 0.28 [0.26, 0.34] |
| 26, coordinates | 1.000000 | 1.05e-12 |

Random sign directions approach the gradient's direction slowly and its magnitude more slowly still: after 256 evaluations the median estimate points within 15° of `g` and misses it by 28% of its length. The 26 coordinate queries recover `g` to 1e-12. Each query pair is one directional measurement, so what it buys depends on which question was asked, and the reverse pass answers all 13 at once.

The example prints one CSV row per seed and budget to stdout (kind, seed, direction count, evaluation count, radius, reference loss, cosine, relative error, activation crossings), counting the oracle's actual calls, and the summary to stderr. A seed reproduces its rows. Individual seeds do not improve at every budget; the rows keep that visible.
