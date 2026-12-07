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
| Trajectory | observe, decode, optimizer step, update, repeated from explicit parameters, optimizer state and random state; run driver stops at the declared loss/resolution boundary | [`Setup::step`, `Setup::run`](src/trajectory.rs) |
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

The second command takes about 4.5 minutes on one CPU. It writes `rows.csv` (one row per run and step, 103,665 rows including terminal stopping records, values to 17 significant digits), `manifest.txt` (source commit, dataset, parameter order, initial point, seeds and every setting) and `figure.svg`, and prints a retained-step overview to stderr. `--seeds N` and `--steps N` shrink a smoke run.

Each row carries the optimizer, rate, estimator, directions, seed, step, cumulative learner queries, the evaluator's value queries and gradient evaluations (counted apart), radius, loss before and after the step, `‖g‖`, `‖ĝ‖`, `‖Δp‖`, `cos(ĝ, g)`, `‖ĝ‖/‖g‖`, `cos(Δp, −g)`, `‖Δp‖/‖g‖`, `⟨g, Δp⟩`, rank and condition (or `deficient`) for least squares, the other decoder's cosine and ratio on the same observations, activation crossings of the probes and of the step, and a status.

![Loss, estimate alignment, step alignment and step size along training, per optimizer](loss_trajectories.svg)

Panels by optimizer, and by column the loss before the step, `cos(ĝ, g)`, `cos(Δp, −g)` and `‖Δp‖/‖g‖`: per learner the median over retained seeds and the interquartile band; no terminal or post-stopping row is included. Loss values above 1e2 sit on the top edge, marked in the panel.

### Paired controls and numerical screening

At each retained pre-update point, `control` in `src/control.rs` applies the exact gradient and an exact-norm-matched estimate to the learner's current optimizer state. Neither branch commits its parameters or state. The original learner alone advances training. Norm matching is a privileged one-step diagnostic, not another value-only learner or a separately trained trajectory.

The CSV adds `control_cosine`, `learner_to_control_cosine`, `control_ratio`, `control_loss_after`, `matched_cosine`, `matched_to_control_cosine`, `matched_ratio` and `matched_loss_after`. Every branch uses the same specified summed squared-error objective. Evaluator value queries include the hypothetical branch evaluations and remain separate from learner queries.

A run stops at its first pre- or post-update loss above 100, a nonfinite step, or a realized probe offset differing from its request by more than 1% in any perturbed coordinate. The terminal row is preserved with a status but omitted from summaries and plots. There are no later rows. This is a declared screening convention, not a mathematical definition of divergence. It avoids interpreting collapsed fixed-radius probes at enormous parameter magnitudes as informative zero slopes.

Summaries must report stopped seeds alongside losses of completed runs. Retained earlier steps from subsequently stopped seeds remain included. Split early steps 1–50 from late steps 51–200 before pooling diagnostics. The CSV's step indices are zero-based. Never include a stopping row or treat undefined cosine as zero. The stderr overview is pooled; use the phase definitions above when summarizing for the paper.

The screened 32-seed run attempts 582 trajectories and records 103,665 rows: 103,573 retained and 92 terminal loss-limit records. None reaches a probe-resolution or nonfinite stop before the loss limit. There are no undefined estimate cosines among retained steps. At averaging `m=16`, momentum stops 18/32 seeds and Adam 2/32; SGD stops none.

| Optimizer, averaging m=16 | Phase | Retained steps | Learner step vs −g | Exact branch vs −g | Learner step vs exact branch |
|---|---|---:|---:|---:|---:|
| SGD | early | 1600 | 0.781 | 1.000 | 0.781 |
| SGD | late | 4800 | 0.775 | 1.000 | 0.775 |
| momentum | early | 1405 | 0.269 | 0.303 | 0.953 |
| momentum | late | 2596 | 0.287 | 0.320 | 0.959 |
| Adam | early | 1600 | 0.238 | 0.258 | 0.961 |
| Adam | late | 4748 | 0.202 | 0.226 | 0.946 |

The paired-control figures, one per phase, read the saved rows without retraining:

```sh
cargo run --release -p aluxcat-deep --example optimizer_controls -- target/loss_trajectories/rows.csv examples/aluxcat-deep
```

![Paired optimizer branches during early training (steps 1–50) on averaging trajectories, m=16: medians and IQRs over retained steps and seeds of the displacement cosine to −g for the learner step, the exact-gradient branch and the norm-matched branch](controls-early.svg)

![Paired optimizer branches during late training (steps 51–200) on averaging trajectories, m=16: medians and IQRs over retained steps and seeds of the displacement cosine to −g for the learner step, the exact-gradient branch and the norm-matched branch](controls-late.svg)

Entries are medians, not an additive decomposition. On early Adam steps the norm-matched branch's median cosine to the exact branch is 0.973, compared with 0.961 for the original estimate. Its cosine to −g is 0.190, so improving agreement with the paired control does not necessarily improve alignment with −g.

Exact-gradient Adam still provides a separate trajectory control: it has 13 non-descent steps in its first 50 and 40 in its last 150. Its gradient and displacement norms shrink substantially between phases. Raw pooled non-descent counts do not measure the relative importance of those steps.

Limitations: one 13-parameter network, weight-space probes, a fixed 25-sample dataset, finite differences at one radius, and frozen optimizer recipes selected on a coarse rate grid. Complete-run losses are conditional on passing screening. Neither the paired branches nor separate exact-gradient runs replicate Dust's activation-space estimator or training protocol.
