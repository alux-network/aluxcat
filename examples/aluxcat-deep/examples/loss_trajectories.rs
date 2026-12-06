//! Training trajectories: at each pre-update point, the exact gradient, the learner's estimate from loss
//! observations, and the displacement its optimizer applied, kept apart.
//!
//! The mathematics lives in the library: observation in `probe`, decoders in `estimate`, optimizers in
//! `optimize`, the step and run in `trajectory`, diagnostics in `evaluate`. This runner chooses the
//! configurations, counts queries, and writes the CSV, the manifest and the figure.
//!
//! ```sh
//! cargo run --release -p aluxcat-deep --example loss_trajectories -- --calibrate
//! cargo run --release -p aluxcat-deep --example loss_trajectories -- --out DIR [--seeds N] [--steps N] [--svg PATH]
//! ```

use aluxcat_deep::{
    Adam, Decoding, Learner, Momentum, Optimizer, Params, Radius, Sensitivity, Setup, Sgd, SplitMix64, Step, Vector,
    control, crossings, diagnose, displace, flatten, loss, probe_point, resolved, samples, unflatten, value_loss,
};
use std::cell::Cell;
use std::fmt::Write as _;
use std::path::PathBuf;

/// The probe radius, per coordinate.
const H: f64 = 1e-4;
/// Stops a run at loss above this descriptive screening threshold.
const LOSS_LIMIT: f64 = 100.0;
/// Momentum `μ`.
const MU: f64 = 0.9;
/// Adam's `β₁`, `β₂` and stabilizer `ε_adam`.
const ADAM: (f64, f64, f64) = (0.9, 0.999, 1e-8);
/// The learning-rate grid the calibration searches.
const RATES: [f64; 9] = [1e-4, 3e-4, 1e-3, 3e-3, 1e-2, 3e-2, 1e-1, 3e-1, 1.0];
/// Learning rates frozen from `--calibrate` (exact-gradient baseline, 200 steps, lowest final loss),
/// before any probing run was collected: SGD, momentum, Adam.
const FROZEN: [f64; 3] = [1e-2, 1e-2, 3e-1];
/// The probing budgets: underdetermined, the boundary, and one that can reach full rank.
const BUDGETS: [usize; 3] = [4, 13, 16];

type Samples = Vec<([f64; 2], f64)>;

/// The optimizers, by name and frozen rate.
#[derive(Clone, Copy)]
enum Choice {
    Sgd(Sgd),
    Momentum(Momentum),
    Adam(Adam),
}

impl Choice {
    fn all(rates: [f64; 3]) -> [(&'static str, f64, Choice); 3] {
        let (b1, b2, eps) = ADAM;
        [
            ("sgd", rates[0], Choice::Sgd(Sgd::new(rates[0]).expect("a positive rate"))),
            ("momentum", rates[1], Choice::Momentum(Momentum::new(rates[1], MU).expect("valid momentum"))),
            ("adam", rates[2], Choice::Adam(Adam::new(rates[2], b1, b2, eps).expect("valid Adam"))),
        ]
    }
}

/// The learners compared: the exact baseline, coordinates, and both decoders at each budget.
fn sensitivities() -> Vec<Sensitivity> {
    let mut out = vec![Sensitivity::Exact, Sensitivity::Coordinates];
    for decoding in [Decoding::Average, Decoding::LeastSquares] {
        out.extend(BUDGETS.iter().map(|&m| Sensitivity::signs(m, decoding).expect("a positive budget")));
    }
    out
}

/// The query counters: the learner's value queries apart from the evaluator's.
#[derive(Default)]
struct Counts {
    learner: Cell<usize>,
    evaluator_values: Cell<usize>,
    evaluator_gradients: Cell<usize>,
}

/// One row: one step of one run.
#[derive(Clone)]
struct Row {
    optimizer: &'static str,
    rate: f64,
    sensitivity: Sensitivity,
    seed: Option<u64>,
    step: usize,
    learner_queries: usize,
    evaluator_values: usize,
    evaluator_gradients: usize,
    loss_before: f64,
    loss_after: f64,
    diagnostics: aluxcat_deep::Diagnostics,
    rank: Option<usize>,
    condition: Option<f64>,
    shadow: Option<(Option<f64>, Option<f64>)>,
    probe_crossings: usize,
    step_crossings: usize,
    status: &'static str,
    paired: Option<aluxcat_deep::Control>,
    exact_loss_after: Option<f64>,
    matched_loss_after: Option<f64>,
}

struct Config {
    seeds: u64,
    steps: usize,
    out: Option<PathBuf>,
    svg: Option<PathBuf>,
    calibrate: bool,
}

fn config() -> Config {
    let args: Vec<String> = std::env::args().collect();
    let value = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned();
    Config {
        seeds: value("--seeds").map_or(32, |v| v.parse().expect("--seeds N")),
        steps: value("--steps").map_or(200, |v| v.parse().expect("--steps N")),
        out: value("--out").map(PathBuf::from),
        svg: value("--svg").map(PathBuf::from),
        calibrate: args.iter().any(|a| a == "--calibrate"),
    }
}

fn main() {
    let config = config();
    let samples = samples();
    if config.calibrate {
        calibrate(&samples, config.steps);
        return;
    }
    let started = std::time::Instant::now();
    let mut rows = Vec::new();
    let mut runs = Vec::new();
    for (name, rate, choice) in Choice::all(FROZEN) {
        for sensitivity in sensitivities() {
            // The exact baseline and coordinates draw no random directions: one run stands for every seed.
            let seeds: Vec<Option<u64>> = match sensitivity {
                Sensitivity::Signs { .. } => (0..config.seeds).map(Some).collect(),
                _ => vec![None],
            };
            for seed in seeds {
                let run = Run { optimizer: name, rate, sensitivity, seed, samples: &samples };
                let (run_rows, failed) = match choice {
                    Choice::Sgd(o) => run.go(&o, config.steps),
                    Choice::Momentum(o) => run.go(&o, config.steps),
                    Choice::Adam(o) => run.go(&o, config.steps),
                };
                runs.push((name, sensitivity, seed, failed));
                rows.extend(run_rows);
            }
        }
    }
    let valid_rows: Vec<Row> = rows.iter().filter(|r| r.status == "ok").cloned().collect();
    let elapsed = started.elapsed();
    summarize(&rows, &runs, config.steps);
    eprintln!("{} rows in {:.1}s", rows.len(), elapsed.as_secs_f64());
    if let Some(dir) = &config.out {
        std::fs::create_dir_all(dir).expect("create the output directory");
        std::fs::write(dir.join("rows.csv"), csv(&rows)).expect("write rows.csv");
        std::fs::write(dir.join("manifest.txt"), manifest(&config)).expect("write manifest.txt");
        std::fs::write(dir.join("figure.svg"), figure(&valid_rows, &runs)).expect("write figure.svg");
        eprintln!("wrote {}", dir.display());
    }
    if let Some(path) = &config.svg {
        std::fs::write(path, figure(&valid_rows, &runs)).expect("write the figure");
    }
}

/// One training run's fixed choices.
struct Run<'a> {
    optimizer: &'static str,
    rate: f64,
    sensitivity: Sensitivity,
    seed: Option<u64>,
    samples: &'a Samples,
}

impl Run<'_> {
    /// Trains for `steps`, answering a row per step taken and whether the run failed.
    fn go<O: Optimizer>(&self, optimizer: &O, steps: usize) -> (Vec<Row>, Option<usize>) {
        let samples = self.samples;
        let counts = Counts::default();
        let setup = Setup { sensitivity: self.sensitivity, optimizer, radius: Radius::new(H).expect("positive") };
        let mut oracle = |v: &Vector| {
            counts.learner.set(counts.learner.get() + 1);
            value_loss(&unflatten(v), samples)
        };
        let exact = |p: &Params| flatten(&loss(p, samples).1);
        let start = Learner { p: probe_point(), state: optimizer.initial(), rng: SplitMix64(self.seed.unwrap_or(0)) };
        let mut rows = Vec::new();
        let mut learner = start;
        let mut failed = None;
        for t in 0..steps {
            let (next, step) = setup.step(&mut oracle, exact, &learner);
            let row = self.evaluate(&counts, t, &learner.p, &learner.state, optimizer, &step);
            let halted = row.status != "ok";
            rows.push(row);
            if halted {
                failed = Some(t);
                break;
            }
            learner = next;
        }
        (rows, failed)
    }

    /// The evaluator: the exact gradient at the pre-update point against the step, by its own queries.
    fn evaluate<O: Optimizer>(
        &self,
        counts: &Counts,
        t: usize,
        p: &Params,
        state: &O::State,
        optimizer: &O,
        step: &Step,
    ) -> Row {
        let samples = self.samples;
        counts.evaluator_gradients.set(counts.evaluator_gradients.get() + 1);
        let (loss_before, gradient) = loss(p, samples);
        let g = flatten(&gradient);
        let next = displace(p, &step.displacement);
        counts.evaluator_values.set(counts.evaluator_values.get() + 1);
        let loss_after = value_loss(&next, samples);
        let diagnostics = diagnose(&g, &step.decoded.estimate, &step.displacement);
        let shadow = match self.sensitivity {
            Sensitivity::Signs { decoding, .. } => {
                let other = if decoding == Decoding::Average { Decoding::LeastSquares } else { Decoding::Average };
                other.decode(&step.observations).map(|d| {
                    let shadow = diagnose(&g, &d.estimate, &step.displacement);
                    (shadow.estimate_cosine, shadow.estimate_ratio)
                })
            }
            _ => None,
        };
        let x = flatten(p);
        let probe_crossings = step
            .observations
            .iter()
            .flat_map(|o| [1.0, -1.0].map(|s| unflatten(&std::array::from_fn(|i| x[i] + s * H * o.direction[i]))))
            .map(|q| crossings(p, &q, samples))
            .sum();
        let finite = loss_after.is_finite() && step.displacement.iter().all(|d| d.is_finite());
        let status = if !finite {
            "nonfinite"
        } else if loss_before > LOSS_LIMIT || loss_after > LOSS_LIMIT {
            "loss_limit"
        } else if !resolved(&x, &step.observations, H) {
            "unresolved_probe"
        } else {
            "ok"
        };
        let paired =
            (status == "ok").then(|| control(optimizer, state, &g, &step.decoded.estimate, &step.displacement));
        let exact_loss_after = paired.map(|c| {
            counts.evaluator_values.set(counts.evaluator_values.get() + 1);
            value_loss(&displace(p, &c.exact_step), samples)
        });
        let matched_loss_after = paired.and_then(|c| c.matched_step).map(|dp| {
            counts.evaluator_values.set(counts.evaluator_values.get() + 1);
            value_loss(&displace(p, &dp), samples)
        });
        Row {
            optimizer: self.optimizer,
            rate: self.rate,
            sensitivity: self.sensitivity,
            seed: self.seed,
            step: t,
            learner_queries: counts.learner.get(),
            evaluator_values: counts.evaluator_values.get(),
            evaluator_gradients: counts.evaluator_gradients.get(),
            loss_before,
            loss_after,
            diagnostics,
            rank: step.decoded.rank,
            condition: step.decoded.condition,
            shadow,
            probe_crossings,
            step_crossings: if finite { crossings(p, &next, samples) } else { 0 },
            status,
            paired,
            exact_loss_after,
            matched_loss_after,
        }
    }
}

/// For each optimizer, the rate on [`RATES`] whose exact-gradient run ends lowest after `steps`.
fn calibrate(samples: &Samples, steps: usize) {
    println!("optimizer,rate,final_loss");
    let mut best = Vec::new();
    for index in 0..3 {
        let mut scores = Vec::new();
        for rate in RATES {
            let (name, _, choice) = Choice::all([rate; 3])[index];
            let run = Run { optimizer: name, rate, sensitivity: Sensitivity::Exact, seed: None, samples };
            let (rows, failed) = match choice {
                Choice::Sgd(o) => run.go(&o, steps),
                Choice::Momentum(o) => run.go(&o, steps),
                Choice::Adam(o) => run.go(&o, steps),
            };
            let last = rows.last().map_or(f64::NAN, |r| r.loss_after);
            let score = if failed.is_some() || !last.is_finite() { f64::INFINITY } else { last };
            println!("{name},{rate:e},{score:.6e}");
            scores.push((score, rate, name));
        }
        best.push(scores.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).expect("a rate"));
    }
    for (score, rate, name) in best {
        eprintln!("{name}: rate {rate:e}, final loss {score:.4e}");
    }
}

fn opt(x: Option<f64>) -> String {
    x.map_or_else(|| "undefined".into(), |v| format!("{v:.17e}"))
}

fn csv(rows: &[Row]) -> String {
    let mut s = String::from(
        "optimizer,rate,estimator,directions,seed,step,learner_queries,evaluator_value_queries,evaluator_gradients,radius,\
         loss_before,loss_after,gradient_norm,estimate_norm,displacement_norm,estimate_cosine,estimate_ratio,\
         displacement_cosine,displacement_ratio,directional,rank,condition,shadow_estimate_cosine,shadow_estimate_ratio,\
         probe_crossings,step_crossings,status\n",
    );
    for r in rows {
        let d = &r.diagnostics;
        let _ = writeln!(
            s,
            "{},{:e},{},{},{},{},{},{},{},{H:e},{:.17e},{:.17e},{:.17e},{:.17e},{:.17e},{},{},{},{},{:.17e},{},{},{},{},{},{},{}",
            r.optimizer,
            r.rate,
            r.sensitivity.name(),
            r.sensitivity.directions(),
            r.seed.map_or(String::new(), |v| v.to_string()),
            r.step,
            r.learner_queries,
            r.evaluator_values,
            r.evaluator_gradients,
            r.loss_before,
            r.loss_after,
            d.gradient_norm,
            d.estimate_norm,
            d.displacement_norm,
            opt(d.estimate_cosine),
            opt(d.estimate_ratio),
            opt(d.displacement_cosine),
            opt(d.displacement_ratio),
            d.directional,
            r.rank.map_or(String::new(), |v| v.to_string()),
            match (r.rank, r.condition) {
                (Some(_), Some(c)) => format!("{c:.17e}"),
                (Some(_), None) => "deficient".into(),
                _ => String::new(),
            },
            r.shadow.map_or(String::new(), |(c, _)| opt(c)),
            r.shadow.map_or(String::new(), |(_, q)| opt(q)),
            r.probe_crossings,
            r.step_crossings,
            r.status
        );
    }
    let mut expanded = String::new();
    for (i, line) in s.lines().enumerate() {
        if i == 0 {
            let _ = writeln!(
                expanded,
                "{line},control_cosine,learner_to_control_cosine,control_ratio,control_loss_after,matched_cosine,matched_to_control_cosine,matched_ratio,matched_loss_after"
            );
        } else {
            let r = &rows[i - 1];
            let c = r.paired;
            let matched_to_control =
                c.and_then(|v| v.matched_step.and_then(|dp| aluxcat_deep::cosine(&dp, &v.exact_step)));
            let _ = writeln!(
                expanded,
                "{line},{},{},{},{},{},{},{},{}",
                opt(c.and_then(|v| v.exact.displacement_cosine)),
                opt(c.and_then(|v| v.learner_to_exact)),
                opt(c.and_then(|v| v.exact.displacement_ratio)),
                opt(r.exact_loss_after),
                opt(c.and_then(|v| v.matched.and_then(|d| d.displacement_cosine))),
                opt(matched_to_control),
                opt(c.and_then(|v| v.matched.and_then(|d| d.displacement_ratio))),
                opt(r.matched_loss_after)
            );
        }
    }
    expanded
}

fn manifest(config: &Config) -> String {
    let git = |args: &[&str]| {
        std::process::Command::new("git")
            .args(args)
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default()
    };
    let dirty = !git(&["status", "--porcelain", "--untracked-files=no"]).is_empty();
    let (b1, b2, eps) = ADAM;
    format!(
        "source_commit = {}{}\n\
         dataset = 25 samples, the 5x5 grid over {{-1, -0.5, 0, 0.5, 1}}^2, target |x0 - x1|\n\
         objective = summed squared error of the two-layer ReLU network (3 hidden units)\n\
         parameter_order = hidden weights row by row (6), hidden biases (3), output weights (3), output bias (1)\n\
         initial_point = START with 0.013 added to each hidden bias = {:?}\n\
         seeds = 0..{} (SplitMix64(seed) per random-direction run; exact and coordinates are deterministic, one run each)\n\
         directions = independent +-1 signs, fresh each step from the run's random state\n\
         radius_h = {H:e}\n\
         budgets_m = {BUDGETS:?}; coordinates = 13 directions (26 queries); exact = reverse-mode gradient, no queries\n\
         decoders = average U^T b / m; least squares, minimum norm, SVD cutoff eps * max(m, n) * sigma_max\n\
         sgd = rate {:e}\n\
         momentum = rate {:e}, mu {MU}, v' = mu v + g, dp = -rate v', v0 = 0, no dampening, no Nesterov, no weight decay\n\
         adam = rate {:e}, beta1 {b1}, beta2 {b2}, eps_adam {eps:e}, bias-corrected, no weight decay\n\
         rate_calibration = exact-gradient baseline, {} steps, grid {RATES:?}, lowest final loss; frozen before probing runs\n\
         screening = loss_limit 100; reject terminal and subsequent steps; probe offset error <= 1%\n\
         controls = same pre-update optimizer state, exact and exact-norm-matched branches; neither advances training\n\
         steps = {}\n",
        git(&["rev-parse", "HEAD"]),
        if dirty { " (dirty working tree)" } else { "" },
        flatten(&probe_point()),
        config.seeds,
        FROZEN[0],
        FROZEN[1],
        FROZEN[2],
        200,
        config.steps
    )
}

/// Quartiles by linear interpolation; `None` for no values.
fn quartiles(mut xs: Vec<f64>) -> Option<(f64, f64, f64)> {
    if xs.is_empty() {
        return None;
    }
    xs.sort_by(f64::total_cmp);
    let n = xs.len() - 1;
    let q = |k: usize| {
        let (lo, rest) = ((k * n) / 4, (k * n) % 4);
        let frac = f64::from(u8::try_from(rest).expect("below 4")) / 4.0;
        if rest == 0 { xs[lo] } else { xs[lo] + frac * (xs[lo + 1] - xs[lo]) }
    };
    Some((q(1), q(2), q(3)))
}

fn label(sensitivity: Sensitivity) -> String {
    match sensitivity {
        Sensitivity::Signs { directions, decoding } => format!("{} m={directions}", decoding.name()),
        other => other.name().to_string(),
    }
}

type RunId = (&'static str, Sensitivity, Option<u64>, Option<usize>);

/// Per optimizer and learner: stopped runs, completed final losses, and retained-step diagnostics.
fn summarize(rows: &[Row], runs: &[RunId], steps: usize) {
    eprintln!(
        "optimizer learner              runs failed  final loss median [IQR]          cos(ĝ,g) med  cos(Δp,−g) med  ‖Δp‖/‖g‖ med  non-descent  above start  queries/run"
    );
    for (name, _, _) in Choice::all(FROZEN) {
        for sensitivity in sensitivities() {
            let ours: Vec<&RunId> = runs.iter().filter(|r| r.0 == name && r.1 == sensitivity).collect();
            let failed = ours.iter().filter(|r| r.3.is_some()).count();
            let mine: Vec<&Row> = rows
                .iter()
                .filter(|r| r.optimizer == name && r.sensitivity == sensitivity && r.status == "ok")
                .collect();
            let finals: Vec<f64> =
                mine.iter().filter(|r| r.step + 1 == steps && r.loss_after.is_finite()).map(|r| r.loss_after).collect();
            let med = |f: &dyn Fn(&Row) -> Option<f64>| {
                quartiles(mine.iter().filter_map(|r| f(r)).collect())
                    .map_or("undefined".into(), |q| format!("{:.4}", q.1))
            };
            let nondescent = mine.iter().filter(|r| r.diagnostics.directional >= 0.0).count();
            let start = |seed: Option<u64>| mine.iter().find(|r| r.seed == seed && r.step == 0).map(|r| r.loss_before);
            let above = mine
                .iter()
                .filter(|r| {
                    r.step + 1 == steps && start(r.seed).is_some_and(|s| r.loss_after > s || r.loss_after.is_nan())
                })
                .count();
            let queries = mine.iter().filter(|r| r.step + 1 == steps).map(|r| r.learner_queries).max().unwrap_or(0);
            eprintln!(
                "{name:<9} {:<20} {:>4} {failed:>6}  {:<32} {:>12}  {:>14}  {:>12}  {:>5}/{:<5}  {above:>5}/{:<5}  {queries}",
                label(sensitivity),
                ours.len(),
                quartiles(finals).map_or("undefined".into(), |q| format!("{:.3e} [{:.3e}, {:.3e}]", q.1, q.0, q.2)),
                med(&|r| r.diagnostics.estimate_cosine),
                med(&|r| r.diagnostics.displacement_cosine),
                med(&|r| r.diagnostics.displacement_ratio),
                nondescent,
                mine.len(),
                ours.len()
            );
        }
    }
}

/// The top of the loss axis, as a power of ten.
const LOSS_CAP: f64 = 2.0;

/// The learners drawn, and their colors.
const DRAWN: [(&str, &str); 6] = [
    ("exact", "#222222"),
    ("coordinates", "#d9480f"),
    ("average m=16", "#2a6fdb"),
    ("least_squares m=4", "#94d82d"),
    ("least_squares m=13", "#37b24d"),
    ("least_squares m=16", "#087f5b"),
];

/// Column `c`'s value in a row: loss before the step, `cos(ĝ, g)`, `cos(Δp, −g)`, `‖Δp‖ / ‖g‖`.
fn metric(r: &Row, c: usize) -> Option<f64> {
    match c {
        0 => Some(r.loss_before),
        1 => r.diagnostics.estimate_cosine,
        2 => r.diagnostics.displacement_cosine,
        _ => r.diagnostics.displacement_ratio,
    }
}

/// Per drawn learner under `optimizer`, the quartiles of column `c` over seeds at each step; a log
/// column keeps only positive finite values.
fn series(
    rows: &[Row],
    optimizer: &str,
    c: usize,
    log: bool,
    steps: usize,
) -> Vec<(&'static str, Vec<(usize, (f64, f64, f64))>)> {
    DRAWN
        .iter()
        .map(|&(key, color)| {
            let mine: Vec<&Row> =
                rows.iter().filter(|r| r.optimizer == optimizer && label(r.sensitivity) == key).collect();
            let points = (0..steps)
                .filter_map(|t| {
                    let at = mine.iter().filter(|r| r.step == t).filter_map(|r| metric(r, c));
                    let at: Vec<f64> = at.filter(|v| !log || (*v > 0.0 && v.is_finite())).collect();
                    quartiles(at).map(|q| (t, q))
                })
                .collect();
            (color, points)
        })
        .collect()
}

/// Each series' interquartile band and median line, through the panel's axes.
fn draw(
    s: &mut String,
    series: &[(&str, Vec<(usize, (f64, f64, f64))>)],
    x: &dyn Fn(usize) -> f64,
    y: &dyn Fn(f64) -> f64,
) {
    for (color, points) in series {
        if points.is_empty() {
            continue;
        }
        let upper = points.iter().map(|(t, q)| format!("{:.2},{:.2}", x(*t), y(q.2)));
        let lower = points.iter().rev().map(|(t, q)| format!("{:.2},{:.2}", x(*t), y(q.0)));
        let band: Vec<String> = upper.chain(lower).collect();
        let _ = writeln!(s, r#"<polygon points="{}" fill="{color}" fill-opacity="0.12"/>"#, band.join(" "));
        let line: Vec<String> = points.iter().map(|(t, q)| format!("{:.2},{:.2}", x(*t), y(q.1))).collect();
        let _ =
            writeln!(s, r#"<polyline points="{}" fill="none" stroke="{color}" stroke-width="1.4"/>"#, line.join(" "));
    }
}

/// The axis range: whole decades around the bands for a log column, `[−1, 1]` for a cosine.
fn range(series: &[(&str, Vec<(usize, (f64, f64, f64))>)], log: bool) -> (f64, f64) {
    if !log {
        return (-1.0, 1.0);
    }
    let values = series.iter().flat_map(|(_, p)| p.iter().flat_map(|(_, q)| [q.0, q.2]));
    let (a, b) = values.fold((f64::INFINITY, 0.0_f64), |(a, b), v| (a.min(v), b.max(v)));
    let (lo, hi) = (a.log10().floor(), b.log10().ceil());
    if lo.is_finite() && hi > lo { (lo, hi) } else { (0.0, 1.0) }
}

/// A grid of panels, optimizers by row, and by column: loss before the step (log), `cos(ĝ, g)`,
/// `cos(Δp, −g)`, `‖Δp‖ / ‖g‖` (log); per learner the median over seeds and the interquartile band.
fn figure(rows: &[Row], runs: &[RunId]) -> String {
    let (pw, ph, ml, mt, gap) = (230.0, 150.0, 70.0, 60.0, 46.0);
    let columns: [(&str, bool); 4] =
        [("loss before step", true), ("cos(ĝ, g)", false), ("cos(Δp, −g)", false), ("‖Δp‖ / ‖g‖", true)];
    let optimizers = Choice::all(FROZEN).map(|(n, rate, _)| (n, rate));
    let steps = rows.iter().map(|r| r.step).max().unwrap_or(0) + 1;
    let width = ml + 4.0 * (pw + gap);
    let height = mt + 3.0 * (ph + gap) + 40.0;
    let mut s = String::new();
    let _ = writeln!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" font-family="sans-serif" font-size="11">
<rect width="{width}" height="{height}" fill="#fff"/>
<text x="{ml}" y="20" font-size="14" font-weight="bold">Gradient, estimate and step along training: medians and IQR over seeds</text>"##
    );
    for (i, (key, color)) in DRAWN.iter().enumerate() {
        let x = ml + f64::from(u8::try_from(i).expect("few")) * 150.0;
        let _ = writeln!(
            s,
            r#"<rect x="{x}" y="30" width="12" height="4" fill="{color}"/><text x="{}" y="36">{key}</text>"#,
            x + 16.0
        );
    }
    for (row_index, (name, rate)) in optimizers.iter().enumerate() {
        let top = mt + f64::from(u8::try_from(row_index).expect("3")) * (ph + gap);
        let failed: usize = runs.iter().filter(|r| r.0 == *name && r.3.is_some()).count();
        let _ = writeln!(
            s,
            r#"<text x="{ml}" y="{}" font-weight="bold">{name}, rate {rate:e}; failed runs: {failed}</text>"#,
            top - 8.0
        );
        for (c, (title, log)) in columns.iter().enumerate() {
            let left = ml + f64::from(u8::try_from(c).expect("4")) * (pw + gap);
            let series = series(rows, name, c, *log, steps);
            let (lo, full) = range(&series, *log);
            // The loss axis stops at 1e2, above the starting loss of about 15; larger values sit on the
            // top edge and the panel says so.
            let hi = if c == 0 { full.min(LOSS_CAP) } else { full };
            let note = if hi < full {
                format!(r##"<tspan fill="#c00"> · above 1e{hi} on the top edge</tspan>"##)
            } else {
                String::new()
            };
            let y = |v: f64| {
                let v = if *log { v.log10() } else { v };
                top + ((hi - v) / (hi - lo)).clamp(0.0, 1.0) * ph
            };
            let x = |t: usize| {
                left + f64::from(u32::try_from(t).expect("few steps"))
                    / f64::from(u32::try_from(steps.max(2) - 1).expect("few"))
                    * pw
            };
            let _ = writeln!(
                s,
                r##"<rect x="{left}" y="{top}" width="{pw}" height="{ph}" fill="none" stroke="#ccc"/><text x="{}" y="{}" text-anchor="middle">{title}{note}</text>"##,
                left + pw / 2.0,
                top + ph + 28.0
            );
            let ticks = if *log { (lo, hi) } else { (-1.0, 1.0) };
            for (v, text) in [
                (ticks.0, if *log { format!("1e{lo}") } else { "−1".into() }),
                (ticks.1, if *log { format!("1e{hi}") } else { "1".into() }),
            ] {
                let yy = if *log { top + (hi - v) / (hi - lo) * ph } else { y(v) };
                let _ = writeln!(
                    s,
                    r#"<text x="{}" y="{}" text-anchor="end" font-size="9">{text}</text>"#,
                    left - 3.0,
                    yy + 3.0
                );
            }
            if !*log {
                let _ = writeln!(
                    s,
                    r##"<line x1="{left}" x2="{}" y1="{}" y2="{}" stroke="#ddd"/>"##,
                    left + pw,
                    y(0.0),
                    y(0.0)
                );
            }
            let _ = writeln!(
                s,
                r#"<text x="{left}" y="{}" font-size="9">0</text><text x="{}" y="{}" font-size="9" text-anchor="end">step {}</text>"#,
                top + ph + 12.0,
                left + pw,
                top + ph + 12.0,
                steps - 1
            );
            draw(&mut s, &series, &x, &y);
        }
    }
    s.push_str("</svg>\n");
    s
}
