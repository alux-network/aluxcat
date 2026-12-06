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
cargo run --release -p aluxcat-deep --example loss_probes -- --svg examples/aluxcat-deep/loss_probes.svg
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

## Along training: gradient, estimate and step

The fixed-point comparison asks what one batch of observations determines. Training asks a second question: at each point `pₜ` of a trajectory, how do three different objects relate?

1. the gradient `gₜ = ∇L_D(pₜ)` of the specified loss;
2. the estimate `ĝₜ` a learner decodes from loss observations;
3. the displacement `Δpₜ` its optimizer actually applies.

This is a small AluxCat experiment on a 13-parameter network with weight-space probes. It illustrates a distinction that matters when reading Dust, but it is not Dust's estimator, training protocol or result.

### The specification

With `P` the parameters, `D` the 25 grid samples and `S` an optimizer's state:

| Map | Meaning | Where |
|---|---|---|
| Objective `L_D : P → ℝ` | summed squared error, `err_sqr` read in `FnCat` | [`value_loss`](src/probe.rs) |
| Exact gradient | the same `err_sqr` read in `Ad<Dual<FnCat>>` | [`loss`](src/train.rs) |
| Observation `(p, h, u) ↦ (u, (L_D(p + hu) − L_D(p − hu)) / 2h)` | `h > 0` enforced by [`Radius`](src/probe.rs) | [`observe`](src/probe.rs) |
| Decoder: nonempty observations `→` sensitivity | averaging or minimum-norm least squares; no observations decode to nothing | [`Decoding`](src/estimate.rs) |
| Optimizer `(S, ĝ) → (S, Δp)` | pure transitions, invalid configurations refused at construction | [`Optimizer`](src/optimize.rs) |
| Update `(p, Δp) ↦ p + Δp` | the parameters' own `Additive` | [`displace`](src/evaluate.rs) |
| Trajectory | observe, decode, optimizer step, update, repeated from explicit parameters, optimizer state and random state; stops at the first non-finite step | [`Setup::step`, `Setup::run`](src/trajectory.rs) |
| Evaluation `(g, ĝ, Δp) ↦ diagnostics` | cosines and norm ratios are undefined (`None`) at zero norm, never 0 | [`diagnose`](src/evaluate.rs) |

The optimizers, with configuration fixed:

- **SGD**: `Δp = −η ĝ`.
- **Momentum** (heavy ball): `v' = μv + ĝ`, `Δp = −η v'`, `v₀ = 0`. No dampening, Nesterov or weight decay. `μ = 0` is SGD.
- **Adam**: `t' = t + 1`, `m' = β₁m + (1 − β₁)ĝ`, `v' = β₂v + (1 − β₂)ĝ⊙ĝ`, `Δp = −η (m'/(1 − β₁^t')) / (sqrt(v'/(1 − β₂^t')) + ε_adam)`, from zero state. `ε_adam` is Adam's stabilizer, neither machine epsilon nor the radius. No weight decay.

A probing learner gets value queries only. The exact baseline is a separately labeled learner handed the gradient. The run hands each step to a read-only watcher, so the evaluator's own queries, the exact gradient and shadow decoding cannot reach parameters, optimizer state or random state; a test runs a trajectory with and without them and compares.

### The laws tested

- Value and reverse-mode interpretations give the same loss at the same point.
- Flattening carries the parameters' addition and scaling.
- Both decoders read the same observations with no further queries; exact slopes on a full-rank design give the gradient by least squares, and a deficient design leaves the null space at zero.
- SGD steps along `−ĝ`, so exact-gradient SGD steps along `−g`. Momentum at `μ = 0` is SGD. Adam matches a three-step case computed by hand.
- Probing learners never ask for the gradient; diagnostics and shadow decoding leave trajectories unchanged.
- Zero vectors leave cosines and ratios undefined.
- The fixed-point medians above still hold.

### The protocol

From the frozen point above (the `START` biases plus 0.013), 200 steps, radius `h = 1e-4`. Learners: the exact baseline, coordinates (26 queries per step, decoded by least squares on the identity design), and averaging and least squares at `m = 4` (underdetermined), `13` (the boundary) and `16` directions per step, fresh sign directions each step from `SplitMix64(seed)`, seeds 0 to 31. The exact baseline and coordinates draw nothing at random, so each has one run.

Learning rates were calibrated once on the exact baseline alone (200 steps, grid 1e-4 to 1, lowest final loss) and frozen before any probing run: SGD 1e-2, momentum 1e-2 with `μ = 0.9`, Adam 3e-1 with `β = (0.9, 0.999)` and `ε_adam = 1e-8`.

```sh
cargo run --release -p aluxcat-deep --example loss_trajectories -- --calibrate
cargo run --release -p aluxcat-deep --example loss_trajectories -- --out target/loss_trajectories --svg examples/aluxcat-deep/loss_trajectories.svg
```

The second command takes about 4.5 minutes on one CPU. It writes `rows.csv` (one row per run and step, 116,400 rows, values to 17 significant digits), `manifest.txt` (source commit, dataset, parameter order, initial point, seeds and every setting) and `figure.svg`, and prints the summary below to stderr. `--seeds N` and `--steps N` shrink a smoke run.

Each row carries the optimizer, rate, estimator, directions, seed, step, cumulative learner queries, the evaluator's value queries and gradient evaluations (counted apart), radius, loss before and after the step, `‖g‖`, `‖ĝ‖`, `‖Δp‖`, `cos(ĝ, g)`, `‖ĝ‖/‖g‖`, `cos(Δp, −g)`, `‖Δp‖/‖g‖`, `⟨g, Δp⟩`, rank and condition (or `deficient`) for least squares, the other decoder's cosine and ratio on the same observations, activation crossings of the probes and of the step, and a status.

![Loss, estimate alignment, step alignment and step size along training, per optimizer](loss_trajectories.svg)

Panels by optimizer, and by column the loss before the step, `cos(ĝ, g)`, `cos(Δp, −g)` and `‖Δp‖/‖g‖`: per learner the median over seeds and the interquartile band. Loss values above 1e2 sit on the top edge, marked in the panel.

### Results

| Optimizer | Learner | Final loss, median [IQR] | `cos(ĝ, g)` | `cos(Δp, −g)` | Non-descent steps | Runs above start | Queries per run |
|---|---|---|---:|---:|---:|---:|---:|
| SGD | exact | 2.20e-3 | 1.000 | 1.000 | 0/200 | 0/1 | 0 |
| SGD | coordinates | 2.21e-3 | 0.999 | 0.999 | 0/200 | 0/1 | 5200 |
| SGD | average m=4 | 8.30e-4 [2.29e-4, 4.95e-3] | 0.497 | 0.497 | 1/6400 | 0/32 | 1600 |
| SGD | average m=16 | 1.24e-3 [1.16e-4, 2.60e-3] | 0.777 | 0.777 | 0/6400 | 0/32 | 6400 |
| SGD | least squares m=4 | 4.59e-3 [2.74e-3, 8.37e-3] | 0.532 | 0.532 | 0/6400 | 0/32 | 1600 |
| SGD | least squares m=13 | 2.24e-3 [2.16e-3, 2.29e-3] | 1.000 | 1.000 | 0/6400 | 0/32 | 5200 |
| SGD | least squares m=16 | 2.21e-3 [2.21e-3, 2.22e-3] | 0.999 | 0.999 | 0/6400 | 0/32 | 6400 |
| momentum | exact | 1.42e-5 | 1.000 | 0.612 | 36/200 | 0/1 | 0 |
| momentum | average m=4 | 4.07e75 [1.31e61, 1.43e104] | 0.500 | −0.372 | 4961/6400 | 24/32 | 1600 |
| momentum | average m=16 | 2.31e1 [6.83e0, 3.26e93] | 0.775 | 0.058 | 3017/6400 | 16/32 | 6400 |
| momentum | least squares m=4 | 5.38e0 [2.05e-2, 6.97e0] | 0.541 | 0.260 | 1720/6400 | 3/32 | 1600 |
| momentum | least squares m=13 | 2.88e-6 [4.82e-8, 2.31e-5] | 1.000 | 0.551 | 1263/6400 | 0/32 | 5200 |
| momentum | least squares m=16 | 1.05e-5 [8.89e-6, 1.13e-5] | 1.000 | 0.583 | 1139/6400 | 0/32 | 6400 |
| Adam | exact | 6.02e-9 | 1.000 | 0.501 | 53/200 | 0/1 | 0 |
| Adam | average m=16 | 9.59e-1 [5.11e-3, 5.38e0] | 0.778 | 0.208 | 1094/6400 | 4/32 | 6400 |
| Adam | least squares m=4 | 5.85e0 [5.12e0, 1.15e1] | 0.539 | 0.188 | 1492/6400 | 6/32 | 1600 |
| Adam | least squares m=13 | 5.54e-8 [3.10e-8, 9.82e-8] | 1.000 | 0.303 | 928/6400 | 0/32 | 5200 |
| Adam | least squares m=16 | 1.34e-8 [1.13e-8, 1.67e-8] | 1.000 | 0.445 | 1518/6400 | 0/32 | 6400 |

Cosines are medians over all steps and seeds. The full table, every learner included, is the run's stderr. No run left the finite numbers, but momentum with averaging ended above its starting loss in 16 to 24 of 32 runs, with losses up to 1e118: those trajectories diverged without overflowing.

What the run shows:

- **Estimate and step are different objects.** With SGD the step's cosine to `−g` is the estimate's cosine to `g`, by construction. With momentum and Adam they part even for the exact gradient: exact-gradient Adam has `cos(ĝ, g) = 1` but a median step cosine of 0.50, and 53 of its 200 steps point uphill. A non-descent step is a local statement about `⟨g, Δp⟩`; the loss after each step is logged separately.
- **Least squares once the design spans the parameters.** At `m = 16`, 28 of 6400 designs per optimizer were rank-deficient; at `m = 13`, 1073 of 6400; at `m = 4`, all. From `m = 13` on, least-squares learners track the exact baseline under every optimizer.
- **Averaging with momentum diverges.** Momentum accumulates the averaging estimate's error, whose magnitude is wrong as well as its direction; its median step cosine falls to −0.37 at `m = 4`. Least squares at `m = 4` under momentum ends below its starting loss in 29 of 32 runs.
- **Lower loss is not better alignment.** SGD with averaging ends lower than exact SGD (median 8.3e-4 against 2.2e-3), because its estimates are larger than `g` (median `‖Δp‖/‖g‖` 0.018 against the rate 0.01) and so take longer effective steps.
- **Equal steps are not equal budgets.** The table's last column is the learner's cumulative value queries; the exact baseline asks none.

Limitations: one small network, weight-space probes, a fixed 25-sample dataset, finite differences at one radius, and one frozen rate per optimizer chosen on the exact baseline. Probe and step activation crossings are reported per row and are not excluded.
