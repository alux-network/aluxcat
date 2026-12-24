//! What did the random probes already tell us? Each seed measures the slope along its sign directions
//! once, and two estimators read the same prefix of those observations: their average, and the
//! minimum-norm least-squares solution. The coordinate control probes each parameter on both sides.
//!
//! Prints one CSV row per estimator, seed and budget, and one for the control, to stdout, a median and
//! interquartile summary to stderr, and with `--svg PATH` draws the figure.

use aluxcat_deep::{
    DIM, Observation, Params, Radius, SplitMix64, Vector, average, coordinate, cosine, crossings, flatten,
    least_squares, loss, observe, preactivations, probe_point, relative_error, samples, unflatten, value_loss,
};
use std::cell::Cell;
use std::fmt::Write as _;

/// The probe radius, per coordinate.
const H: f64 = 1e-4;

fn radius() -> Radius {
    Radius::new(H).expect("a positive radius")
}
/// The direction counts reported; 13 gives the random designs the control's 26 evaluations.
const BUDGETS: [usize; 9] = [1, 2, 4, 8, 13, 16, 32, 64, 128];
/// The seeds `0..SEEDS`.
const SEEDS: u64 = 32;
/// The estimators read from the random observations, as named in the output.
const ESTIMATORS: [&str; 2] = ["average", "least_squares"];

/// One estimate, scored against the reverse-mode gradient by the evaluator.
struct Row {
    estimator: &'static str,
    seed: Option<u64>,
    directions: usize,
    evals: usize,
    cosine: Option<f64>,
    rel_err: f64,
    rank: Option<usize>,
    condition: Option<f64>,
    crossings: usize,
}

/// The relative errors of one estimator at one evaluation count.
struct Band {
    evals: usize,
    quartiles: (f64, f64, f64),
    errors: Vec<f64>,
}

/// The frozen point and what the learner may ask of it.
struct Experiment {
    samples: Vec<([f64; 2], f64)>,
    at: Params,
    p: Vector,
    g: Vector,
    calls: Cell<usize>,
}

impl Experiment {
    /// The value oracle, counting its calls.
    fn oracle(&self) -> impl FnMut(&Vector) -> f64 + '_ {
        |v| {
            self.calls.set(self.calls.get() + 1);
            value_loss(&unflatten(v), &self.samples)
        }
    }

    /// Activation crossings of the two probes along `u`, checked apart from the oracle.
    fn crossed(&self, u: &Vector) -> usize {
        [1.0, -1.0]
            .iter()
            .map(|s| crossings(&self.at, &unflatten(&std::array::from_fn(|i| self.p[i] + s * H * u[i])), &self.samples))
            .sum()
    }

    /// Scores `estimate` as one row.
    fn row(
        &self,
        estimator: &'static str,
        seed: Option<u64>,
        directions: usize,
        evals: usize,
        estimate: &Vector,
    ) -> Row {
        Row {
            estimator,
            seed,
            directions,
            evals,
            cosine: cosine(estimate, &self.g),
            rel_err: relative_error(estimate, &self.g),
            rank: None,
            condition: None,
            crossings: 0,
        }
    }

    /// The rows of one seed: its observations collected once, both estimators at every budget.
    fn seed(&self, seed: u64) -> Vec<Row> {
        let mut rng = SplitMix64(seed);
        let dirs: Vec<Vector> = (0..BUDGETS[BUDGETS.len() - 1]).map(|_| rng.signs()).collect();
        let before = self.calls.get();
        let observed: Vec<Observation> = observe(&mut self.oracle(), &self.p, radius(), &dirs);
        assert_eq!(self.calls.get() - before, 2 * dirs.len(), "two value queries per direction");
        let crossed: Vec<usize> = dirs.iter().map(|u| self.crossed(u)).collect();
        let mut rows = Vec::new();
        for m in BUDGETS {
            let (prefix, crossings) = (&observed[..m], crossed[..m].iter().sum());
            let fit = least_squares(prefix);
            let mut avg = self.row(ESTIMATORS[0], Some(seed), m, 2 * m, &average(prefix));
            let mut lsq = self.row(ESTIMATORS[1], Some(seed), m, 2 * m, &fit.estimate);
            (avg.crossings, lsq.crossings, lsq.rank, lsq.condition) =
                (crossings, crossings, Some(fit.rank), fit.condition);
            rows.extend([avg, lsq]);
        }
        assert_eq!(self.calls.get() - before, 2 * dirs.len(), "the estimators ask no further queries");
        rows
    }

    /// The coordinate control: each parameter probed on both sides.
    fn control(&self) -> Row {
        let before = self.calls.get();
        let estimate = coordinate(&mut self.oracle(), &self.p, radius());
        let mut row = self.row("coordinate", None, DIM, self.calls.get() - before, &estimate);
        let units = (0..DIM).map(|i| std::array::from_fn(|j| if i == j { 1.0 } else { 0.0 }));
        row.crossings = units.map(|u: Vector| self.crossed(&u)).sum();
        row
    }
}

fn main() {
    let svg = std::env::args().skip_while(|a| a != "--svg").nth(1);
    let samples = samples();
    let at = probe_point();
    let (reference, gradient) = loss(&at, &samples);
    let values = value_loss(&at, &samples);
    assert!((reference - values).abs() <= 1e-12 * reference, "AD loss {reference} vs value loss {values}");
    let margin = preactivations(&at, &samples).iter().fold(f64::INFINITY, |m, z| m.min(z.abs()));
    let experiment = Experiment { p: flatten(&at), g: flatten(&gradient), samples, at, calls: Cell::new(0) };

    let random: Vec<Row> = (0..SEEDS).flat_map(|seed| experiment.seed(seed)).collect();
    let control = experiment.control();

    println!("# point: START with hidden biases + 0.013; params {:?}", experiment.p);
    println!("# smallest |hidden preactivation| on the grid: {margin:.4}; radius h = {H:e} per coordinate");
    println!(
        "# samples: 25 (5x5 grid); loss: summed squared error; reference: Ad<Dual<FnCat>> gradient, |g| = {:.6}",
        norm(&experiment.g)
    );
    println!(
        "# directions: independent ±1 signs from SplitMix64(seed), seeds 0..{SEEDS}, observed once, prefixes shared"
    );
    println!("# least squares: minimum-norm SVD solution, cutoff eps * max(m, n) * sigma_max");
    println!("estimator,seed,directions,evals,radius,ref_loss,cosine,rel_err,rank,condition,crossings");
    for row in random.iter().chain([&control]) {
        println!(
            "{},{},{},{},{H:e},{reference:.12},{},{:.6e},{},{},{}",
            row.estimator,
            row.seed.map_or(String::new(), |s| s.to_string()),
            row.directions,
            row.evals,
            row.cosine.map_or("undefined".into(), |c| format!("{c:.6}")),
            row.rel_err,
            row.rank.map_or(String::new(), |r| r.to_string()),
            match (row.rank, row.condition) {
                (Some(_), Some(c)) => format!("{c:.4}"),
                (Some(_), None) => "deficient".into(),
                _ => String::new(),
            },
            row.crossings
        );
    }

    let bands = summarize(&random, &control);
    if let Some(path) = svg {
        std::fs::write(&path, figure(&bands, &control)).expect("write the figure");
        eprintln!("figure: {path}");
    }
}

/// Prints the median and interquartile range of each estimator at each budget to stderr, and answers
/// the relative-error bands, averaging first.
fn summarize(random: &[Row], control: &Row) -> [Vec<Band>; 2] {
    eprintln!(
        "evals  full rank  cond. median  averaging rel. error [IQR]     least squares rel. error [IQR]   cosine avg / lsq"
    );
    let mut bands = [Vec::new(), Vec::new()];
    for m in BUDGETS {
        let of =
            |name: &str| -> Vec<&Row> { random.iter().filter(|r| r.directions == m && r.estimator == name).collect() };
        let (avg, lsq) = (of(ESTIMATORS[0]), of(ESTIMATORS[1]));
        let full = lsq.iter().filter(|r| r.condition.is_some()).count();
        let conditions: Vec<f64> = lsq.iter().filter_map(|r| r.condition).collect();
        let errors = |rows: &[&Row]| -> Vec<f64> { rows.iter().map(|r| r.rel_err).collect() };
        let cosines = |rows: &[&Row]| quartiles(rows.iter().filter_map(|r| r.cosine).collect()).1;
        let (a, l) = (quartiles(errors(&avg)), quartiles(errors(&lsq)));
        eprintln!(
            "{:>5}  {full:>2}/{:<2}      {:>8}      {:.3e} [{:.3e}, {:.3e}]   {:.3e} [{:.3e}, {:.3e}]   {:.3} / {:.6}",
            2 * m,
            lsq.len(),
            if conditions.is_empty() { "-".into() } else { format!("{:.2}", quartiles(conditions).1) },
            a.1,
            a.0,
            a.2,
            l.1,
            l.0,
            l.2,
            cosines(&avg),
            cosines(&lsq)
        );
        bands[0].push(Band { evals: 2 * m, quartiles: a, errors: errors(&avg) });
        bands[1].push(Band { evals: 2 * m, quartiles: l, errors: errors(&lsq) });
    }
    eprintln!(
        "coordinate control: {} evals, cosine {:.6}, rel. error {:.2e}, crossings {}",
        control.evals,
        control.cosine.unwrap_or(f64::NAN),
        control.rel_err,
        control.crossings
    );
    bands
}

fn norm(a: &Vector) -> f64 {
    a.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// The first quartile, median and third quartile, interpolating linearly between order statistics.
fn quartiles(mut xs: Vec<f64>) -> (f64, f64, f64) {
    xs.sort_by(f64::total_cmp);
    let q = |k: usize| {
        let (lo, rest) = ((k * (xs.len() - 1)) / 4, (k * (xs.len() - 1)) % 4);
        let frac = f64::from(u8::try_from(rest).expect("below 4")) / 4.0;
        if rest == 0 { xs[lo] } else { xs[lo] + frac * (xs[lo + 1] - xs[lo]) }
    };
    (q(1), q(2), q(3))
}

/// Relative error against scalar loss evaluations, both on log axes: for each estimator the per-seed
/// points, the interquartile band and the median line, and the coordinate control.
fn figure(bands: &[Vec<Band>; 2], control: &Row) -> String {
    let (w, h, l, r, t, b) = (680.0, 460.0, 72.0, 24.0, 60.0, 52.0);
    let log2 = |evals: usize| f64::from(u32::try_from(evals).expect("a small count")).log2();
    let x = |evals: usize| l + (log2(evals) - 1.0) / 7.0 * (w - l - r);
    let errors = bands.iter().flatten().flat_map(|band| &band.errors).chain([&control.rel_err]);
    let (least, most) = errors.fold((f64::INFINITY, 0.0_f64), |(lo, hi), e| (lo.min(*e), hi.max(*e)));
    let (bottom, top) = (least.log10().floor(), most.log10().ceil());
    let y = |e: f64| t + (top - e.log10()) / (top - bottom) * (h - t - b);
    let mut s = String::new();
    let _ = write!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" font-family="sans-serif" font-size="12">
<rect width="{w}" height="{h}" fill="#fff"/>
<text x="{l}" y="22" font-size="14" font-weight="bold">The same observations, read two ways</text>
"##
    );
    let mut decade = bottom;
    while decade <= top {
        let yy = y(10f64.powf(decade));
        let _ = writeln!(
            s,
            r##"<line x1="{l}" x2="{}" y1="{yy}" y2="{yy}" stroke="#e5e5e5"/><text x="{}" y="{}" text-anchor="end">1e{decade}</text>"##,
            w - r,
            l - 8.0,
            yy + 4.0
        );
        decade += 1.0;
    }
    for k in 1..=8 {
        let xx = x(1 << k);
        let _ = writeln!(
            s,
            r##"<line x1="{xx}" x2="{xx}" y1="{t}" y2="{}" stroke="#e5e5e5"/><text x="{xx}" y="{}" text-anchor="middle">{}</text>"##,
            h - b,
            h - b + 16.0,
            1 << k
        );
    }
    let _ = writeln!(
        s,
        r#"<text x="{}" y="{}" text-anchor="middle">full-dataset loss evaluations</text><text transform="translate(16 {}) rotate(-90)" text-anchor="middle">relative error to the reverse-mode gradient</text>"#,
        (l + w - r) / 2.0,
        h - 12.0,
        (t + h - b) / 2.0
    );
    let point = |evals: usize, e: f64| format!("{},{}", x(evals), y(e));
    let labels = ["averaging", "least squares"];
    let mut lx = l;
    for (label, color) in labels.iter().zip(["#2a6fdb", "#2f9e44"]) {
        let _ = writeln!(
            s,
            r#"<rect x="{lx}" y="34" width="14" height="10" fill="{color}" fill-opacity="0.18"/><line x1="{lx}" x2="{}" y1="39" y2="39" stroke="{color}" stroke-width="2"/><text x="{}" y="43">{label}, median and IQR</text>"#,
            lx + 14.0,
            lx + 20.0
        );
        lx += 215.0;
    }
    for (series, color) in bands.iter().zip(["#2a6fdb", "#2f9e44"]) {
        let upper = series.iter().map(|band| point(band.evals, band.quartiles.2));
        let lower = series.iter().rev().map(|band| point(band.evals, band.quartiles.0));
        let area: Vec<String> = upper.chain(lower).collect();
        let _ = writeln!(s, r#"<polygon points="{}" fill="{color}" fill-opacity="0.18"/>"#, area.join(" "));
        for band in series {
            for e in &band.errors {
                let _ = writeln!(
                    s,
                    r#"<circle cx="{}" cy="{}" r="1.6" fill="{color}" fill-opacity="0.35"/>"#,
                    x(band.evals),
                    y(*e)
                );
            }
        }
        let median: Vec<String> = series.iter().map(|band| point(band.evals, band.quartiles.1)).collect();
        let _ =
            writeln!(s, r#"<polyline points="{}" fill="none" stroke="{color}" stroke-width="2"/>"#, median.join(" "));
    }
    let (cx, cy) = (x(control.evals), y(control.rel_err));
    let _ = writeln!(
        s,
        r##"<path d="M{} {cy} L{cx} {} L{} {cy} L{cx} {} Z" fill="#d9480f"/>"##,
        cx - 6.0,
        cy - 6.0,
        cx + 6.0,
        cy + 6.0
    );
    let _ = writeln!(
        s,
        r##"<path d="M{lx} 39 L{} 33 L{} 39 L{} 45 Z" fill="#d9480f"/><text x="{}" y="43" fill="#d9480f">coordinate control ({} evals)</text>"##,
        lx + 6.0,
        lx + 12.0,
        lx + 6.0,
        lx + 18.0,
        control.evals
    );
    s.push_str("</svg>\n");
    s
}
