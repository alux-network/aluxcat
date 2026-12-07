//! The paired-control figure from a saved `loss_trajectories` run, without retraining: averaging with
//! `m = 16`, one figure per phase (early steps 1–50, late 51–200), per optimizer the median and interquartile range
//! over retained steps of all seeds of three displacement cosines to `−g`: the learner's step, the
//! exact-gradient branch and the norm-matched branch at the same parameters and optimizer state.
//!
//! ```sh
//! cargo run --release -p aluxcat-deep --example optimizer_controls -- target/loss_trajectories/rows.csv examples/aluxcat-deep
//! ```
//!
//! writes `controls-early.svg` and `controls-late.svg` into the directory.

use std::fmt::Write as _;

/// The branches: CSV column, label, color, marker.
const BRANCHES: [(&str, &str, &str, Marker); 3] = [
    ("displacement_cosine", "learner step", "#1f5fbf", Marker::Circle),
    ("control_cosine", "exact-gradient branch", "#2b2b2b", Marker::Square),
    ("matched_cosine", "norm-matched branch", "#2b8a3e", Marker::Triangle),
];
const OPTIMIZERS: [(&str, &str); 3] = [("sgd", "SGD"), ("momentum", "Momentum"), ("adam", "Adam")];
/// The phases, one figure each: file suffix, title, zero-based step indices.
const PHASES: [(&str, &str, std::ops::Range<usize>); 2] =
    [("early", "Early training: steps 1–50", 0..50), ("late", "Late training: steps 51–200", 50..200)];

#[derive(Clone, Copy)]
enum Marker {
    Circle,
    Square,
    Triangle,
}

/// Quartiles by linear interpolation at index `(n − 1) q`; `None` for no values.
fn quartiles(mut xs: Vec<f64>) -> Option<[f64; 3]> {
    xs.sort_by(f64::total_cmp);
    let n = u32::try_from(xs.len().checked_sub(1)?).expect("few rows");
    Some([1, 2, 3].map(|k| {
        let (lo, rest) = ((k * n / 4) as usize, k * n % 4);
        let frac = f64::from(rest) / 4.0;
        if rest == 0 { xs[lo] } else { xs[lo] + frac * (xs[lo + 1] - xs[lo]) }
    }))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (input, output) =
        (args.get(1).expect("rows.csv"), std::path::Path::new(args.get(2).expect("an output directory")));
    let csv = std::fs::read_to_string(input).expect("read rows.csv");
    let mut lines = csv.lines();
    let header: Vec<&str> = lines.next().expect("a header").split(',').collect();
    let col = |name: &str| header.iter().position(|h| *h == name).expect("a trajectories rows.csv");
    let rows: Vec<Vec<&str>> = lines
        .map(|l| l.split(',').collect::<Vec<_>>())
        .filter(|f| f[col("estimator")] == "average" && f[col("directions")] == "16" && f[col("status")] == "ok")
        .collect();
    // Per optimizer, phase and branch; undefined cosines are left out, never read as zero.
    let stat = |optimizer: &str, steps: &std::ops::Range<usize>, column: &str| {
        quartiles(
            rows.iter()
                .filter(|f| f[col("optimizer")] == optimizer)
                .filter(|f| steps.contains(&f[col("step")].parse().expect("a step")))
                .filter_map(|f| f[col(column)].parse().ok())
                .collect(),
        )
    };
    for (suffix, title, steps) in &PHASES {
        let path = output.join(format!("controls-{suffix}.svg"));
        std::fs::write(path, figure(title, steps, &stat)).expect("write the figure");
    }
}

fn marker(s: &mut String, kind: Marker, x: f64, y: f64, color: &str) {
    let _ = match kind {
        Marker::Circle => writeln!(s, r#"<circle cx="{x:.2}" cy="{y:.2}" r="3.4" fill="{color}"/>"#),
        Marker::Square => {
            writeln!(s, r#"<rect x="{:.2}" y="{:.2}" width="6.4" height="6.4" fill="{color}"/>"#, x - 3.2, y - 3.2)
        }
        Marker::Triangle => writeln!(
            s,
            r#"<polygon points="{x:.2},{:.2} {:.2},{:.2} {:.2},{:.2}" fill="{color}"/>"#,
            y - 4.0,
            x - 3.8,
            y + 3.0,
            x + 3.8,
            y + 3.0
        ),
    };
}

/// One panel for the phase `title` over `steps`, on the cosine domain `[−1, 1]`, 432 × 230 pt.
fn figure(
    title: &str,
    steps: &std::ops::Range<usize>,
    stat: &dyn Fn(&str, &std::ops::Range<usize>, &str) -> Option<[f64; 3]>,
) -> String {
    let (w, h, ml, mt, ph, pw) = (432.0, 230.0, 46.0, 22.0, 140.0, 378.0);
    // A 6 pt inset keeps the markers at ±1 inside the frame.
    let y = |v: f64| mt + 6.0 + (1.0 - v) / 2.0 * (ph - 12.0);
    let mut s = String::new();
    let _ = writeln!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}pt" height="{h}pt" viewBox="0 0 {w} {h}" font-family="'DejaVu Sans', Helvetica, Arial, sans-serif" font-size="9.5" fill="#1a1a1a">
<rect width="{w}" height="{h}" fill="#fff"/>
<text x="{}" y="{}" text-anchor="middle" font-weight="bold">{title}</text>
<rect x="{ml}" y="{mt}" width="{pw}" height="{ph}" fill="none" stroke="#4a4a4a" stroke-width="0.7"/>
<text transform="translate(11 {}) rotate(-90)" text-anchor="middle">cos(Δp, −g)</text>
<text x="{ml}" y="{}" fill="#555">Averaging, m = 16. The exact branch keeps the learner's optimizer state.</text>
<text x="{ml}" y="{}" fill="#555">Points: medians; bars: IQRs over retained steps and seeds, not confidence intervals.</text>"##,
        ml + pw / 2.0,
        mt - 7.0,
        mt + ph / 2.0,
        mt + ph + 48.0,
        mt + ph + 61.0
    );
    for ((_, label, color, kind), lx) in BRANCHES.iter().zip([ml, ml + 100.0, ml + 240.0]) {
        marker(&mut s, *kind, lx + 4.0, mt + ph + 29.0, color);
        let _ = writeln!(s, r#"<text x="{}" y="{}">{label}</text>"#, lx + 11.0, mt + ph + 32.3);
    }
    for (v, tick) in [(-1.0, "−1.0"), (-0.5, "−0.5"), (0.0, "0.0"), (0.5, "0.5"), (1.0, "1.0")] {
        let stroke = if tick == "0.0" { "#9a9a9a" } else { "#e3e3e3" };
        let _ = writeln!(
            s,
            r#"<line x1="{ml}" x2="{}" y1="{yy}" y2="{yy}" stroke="{stroke}" stroke-width="0.6"/>
<text x="{}" y="{}" text-anchor="end">{tick}</text>"#,
            ml + pw,
            ml - 4.0,
            y(v) + 3.3,
            yy = y(v)
        );
    }
    for (center, (name, label)) in [1.0, 3.0, 5.0].into_iter().map(|c| ml + c * pw / 6.0).zip(OPTIMIZERS) {
        let _ = writeln!(s, r#"<text x="{center}" y="{}" text-anchor="middle">{label}</text>"#, mt + ph + 13.0);
        for ((column, _, color, kind), dx) in BRANCHES.iter().zip([-16.0, 0.0, 16.0]) {
            if let Some([q1, median, q3]) = stat(name, steps, column) {
                let x = center + dx;
                let _ = writeln!(
                    s,
                    r#"<line x1="{x}" x2="{x}" y1="{:.2}" y2="{:.2}" stroke="{color}" stroke-width="1.3"/>"#,
                    y(q1),
                    y(q3)
                );
                marker(&mut s, *kind, x, y(median), color);
            }
        }
    }
    s.push_str("</svg>\n");
    s
}
