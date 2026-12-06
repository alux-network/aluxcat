//! What another two evaluations buy: the gradient a learner recovers from pairs of loss values,
//! against the one reverse mode gives, at one frozen point of the network.
//!
//! Prints one CSV row per seed and budget, and one for the coordinate control, to stdout, a median and
//! interquartile summary to stderr, and with `--svg PATH` draws the figure.

use aluxcat_deep::{
    DIM, Params, SplitMix64, Vector, coordinate, cosine, crossings, flatten, loss, preactivations, probe_point,
    relative_error, running, samples, unflatten, value_loss,
};
use std::cell::Cell;
use std::fmt::Write as _;

/// The probe radius, per coordinate.
const H: f64 = 1e-4;
/// The direction counts reported.
const BUDGETS: [usize; 8] = [1, 2, 4, 8, 16, 32, 64, 128];
/// The seeds `0..SEEDS`.
const SEEDS: u64 = 32;

/// One estimate: a seed's after `directions` pairs of queries, or the coordinate control's.
struct Row {
    seed: Option<u64>,
    directions: usize,
    evals: usize,
    cosine: Option<f64>,
    rel_err: f64,
    crossings: usize,
}

/// The cosines at one evaluation count: its quartiles and every seed's value.
struct Band {
    evals: usize,
    quartiles: (f64, f64, f64),
    cosines: Vec<f64>,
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

    /// The rows of one seed, at every budget.
    fn seed(&self, seed: u64) -> Vec<Row> {
        let mut rng = SplitMix64(seed);
        let dirs: Vec<Vector> = (0..BUDGETS[BUDGETS.len() - 1]).map(|_| rng.signs()).collect();
        let before = self.calls.get();
        let estimates = running(&mut self.oracle(), &self.p, H, &dirs);
        assert_eq!(self.calls.get() - before, 2 * dirs.len(), "two value queries per direction");
        let mut crossed = 0;
        let mut rows = Vec::new();
        for (m, (estimate, u)) in (1..).zip(estimates.iter().zip(&dirs)) {
            crossed += self.crossed(u);
            if BUDGETS.contains(&m) {
                rows.push(Row {
                    seed: Some(seed),
                    directions: m,
                    evals: 2 * m,
                    cosine: cosine(estimate, &self.g),
                    rel_err: relative_error(estimate, &self.g),
                    crossings: crossed,
                });
            }
        }
        rows
    }

    /// The coordinate control: each parameter probed on both sides.
    fn control(&self) -> Row {
        let before = self.calls.get();
        let estimate = coordinate(&mut self.oracle(), &self.p, H);
        let units = (0..DIM).map(|i| std::array::from_fn(|j| if i == j { 1.0 } else { 0.0 }));
        Row {
            seed: None,
            directions: DIM,
            evals: self.calls.get() - before,
            cosine: cosine(&estimate, &self.g),
            rel_err: relative_error(&estimate, &self.g),
            crossings: units.map(|u: Vector| self.crossed(&u)).sum(),
        }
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
        "# directions: independent ±1 signs from SplitMix64(seed), seeds 0..{SEEDS}, prefixes reused across budgets"
    );
    println!("kind,seed,directions,evals,radius,ref_loss,cosine,rel_err,crossings");
    for (kind, row) in random.iter().map(|r| ("random", r)).chain([("coordinate", &control)]) {
        println!(
            "{kind},{},{},{},{H:e},{reference:.12},{},{:.6},{}",
            row.seed.map_or(String::new(), |s| s.to_string()),
            row.directions,
            row.evals,
            row.cosine.map_or("undefined".into(), |c| format!("{c:.6}")),
            row.rel_err,
            row.crossings
        );
    }

    let bands = summarize(&random, &control);
    if let Some(path) = svg {
        std::fs::write(&path, figure(&bands, &control)).expect("write the figure");
        eprintln!("figure: {path}");
    }
}

/// Prints the median and interquartile range at each budget to stderr, and answers the cosine bands.
fn summarize(random: &[Row], control: &Row) -> Vec<Band> {
    eprintln!("evals  cosine median [IQR]        rel. error median [IQR]   undefined  crossings");
    let mut bands = Vec::new();
    for m in BUDGETS {
        let rows: Vec<&Row> = random.iter().filter(|r| r.directions == m).collect();
        let cosines: Vec<f64> = rows.iter().filter_map(|r| r.cosine).collect();
        let (c, e) = (quartiles(cosines.clone()), quartiles(rows.iter().map(|r| r.rel_err).collect()));
        eprintln!(
            "{:>5}  {:.3} [{:.3}, {:.3}]       {:.3} [{:.3}, {:.3}]       {:>2}         {}",
            2 * m,
            c.1,
            c.0,
            c.2,
            e.1,
            e.0,
            e.2,
            rows.len() - cosines.len(),
            rows.iter().map(|r| r.crossings).sum::<usize>()
        );
        bands.push(Band { evals: 2 * m, quartiles: c, cosines });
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

/// Cosine against scalar loss evaluations, on a log axis: per-seed points, the interquartile band, the
/// median line, and the coordinate control.
fn figure(bands: &[Band], control: &Row) -> String {
    let (w, h, l, r, t, b) = (640.0, 400.0, 64.0, 24.0, 40.0, 52.0);
    let log2 = |evals: usize| f64::from(u32::try_from(evals).expect("a small count")).log2();
    let x = |evals: usize| l + (log2(evals) - 1.0) / 7.0 * (w - l - r);
    // The cosine axis runs from 0, or lower in quarters when a seed points away, up to 1.
    let least = bands.iter().flat_map(|band| &band.cosines).fold(0.0_f64, |m, c| m.min(*c));
    let lo = (least * 4.0).floor() / 4.0;
    let y = |c: f64| t + (1.0 - c) / (1.0 - lo) * (h - t - b);
    let mut s = String::new();
    let _ = write!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" font-family="sans-serif" font-size="12">
<rect width="{w}" height="{h}" fill="#fff"/>
<text x="{l}" y="22" font-size="14" font-weight="bold">Gradient direction recovered from loss values alone</text>
"##
    );
    let mut c = lo;
    while c <= 1.0 + 1e-9 {
        let (yy, stroke) = (y(c), if c == 0.0 { "#999" } else { "#e5e5e5" });
        let _ = writeln!(
            s,
            r#"<line x1="{l}" x2="{}" y1="{yy}" y2="{yy}" stroke="{stroke}"/><text x="{}" y="{}" text-anchor="end">{c}</text>"#,
            w - r,
            l - 8.0,
            yy + 4.0
        );
        c += 0.25;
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
        r#"<text x="{}" y="{}" text-anchor="middle">full-dataset loss evaluations</text><text transform="translate(16 {}) rotate(-90)" text-anchor="middle">cosine to the reverse-mode gradient</text>"#,
        (l + w - r) / 2.0,
        h - 12.0,
        (t + h - b) / 2.0
    );
    let point = |evals: usize, c: f64| format!("{},{}", x(evals), y(c));
    let upper = bands.iter().map(|band| point(band.evals, band.quartiles.2));
    let lower = bands.iter().rev().map(|band| point(band.evals, band.quartiles.0));
    let band: Vec<String> = upper.chain(lower).collect();
    let _ = writeln!(s, r##"<polygon points="{}" fill="#2a6fdb" fill-opacity="0.18"/>"##, band.join(" "));
    for band in bands {
        for c in &band.cosines {
            let _ = writeln!(
                s,
                r##"<circle cx="{}" cy="{}" r="1.6" fill="#2a6fdb" fill-opacity="0.35"/>"##,
                x(band.evals),
                y(*c)
            );
        }
    }
    let median: Vec<String> = bands.iter().map(|band| point(band.evals, band.quartiles.1)).collect();
    let _ = writeln!(s, r##"<polyline points="{}" fill="none" stroke="#2a6fdb" stroke-width="2"/>"##, median.join(" "));
    let (cx, cy) = (x(control.evals), y(control.cosine.unwrap_or(f64::NAN)));
    let _ = writeln!(
        s,
        r##"<path d="M{} {cy} L{cx} {} L{} {cy} L{cx} {} Z" fill="#d9480f"/><text x="{}" y="{}" fill="#d9480f">coordinate control ({} evals)</text>"##,
        cx - 6.0,
        cy - 6.0,
        cx + 6.0,
        cy + 6.0,
        cx + 8.0,
        cy + 16.0,
        control.evals
    );
    let _ = writeln!(
        s,
        r##"<text x="{}" y="{}" fill="#2a6fdb">random signs: median, IQR, 32 seeds</text>"##,
        x(2) + 4.0,
        y(lo) - 10.0
    );
    s.push_str("</svg>\n");
    s
}
