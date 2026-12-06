//! The paired-control figure from a saved `loss_trajectories` run, without retraining: averaging with
//! `m = 16`, per optimizer and phase (early steps 1–50, late 51–200), the median and interquartile range
//! over retained steps of all seeds of three displacement cosines to `−g`: the learner's step, the
//! exact-gradient branch and the norm-matched branch at the same parameters and optimizer state.
//!
//! ```sh
//! cargo run --release -p aluxcat-deep --example optimizer_controls -- target/loss_trajectories/rows.csv examples/aluxcat-deep/optimizer-controls.svg
//! ```

use std::fmt::Write as _;

/// The branches: CSV column, label, color, marker.
const BRANCHES: [(&str, &str, &str, Marker); 3] = [
    ("displacement_cosine", "learner step", "#1f5fbf", Marker::Circle),
    ("control_cosine", "exact-gradient branch", "#2b2b2b", Marker::Square),
    ("matched_cosine", "norm-matched branch", "#2b8a3e", Marker::Triangle),
];
const OPTIMIZERS: [(&str, &str); 3] = [("sgd", "SGD"), ("momentum", "Momentum"), ("adam", "Adam")];
/// Phases as zero-based step ranges.
const PHASES: [(&str, std::ops::Range<usize>); 2] = [("Early: steps 1–50", 0..50), ("Late: steps 51–200", 50..200)];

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
    let (input, output) = (args.get(1).expect("rows.csv"), args.get(2).expect("output svg"));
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
    std::fs::write(output, figure(&stat)).expect("write the figure");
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

/// Two panels, early and late, on the cosine domain `[−1, 1]`, 576 × 216 pt.
fn figure(stat: &dyn Fn(&str, &std::ops::Range<usize>, &str) -> Option<[f64; 3]>) -> String {
    let (w, h, ml, mt, ph, pw, gap) = (576.0, 216.0, 46.0, 22.0, 140.0, 252.0, 18.0);
    let y = |v: f64| mt + (1.0 - v) / 2.0 * ph;
    let mut s = String::new();
    let _ = writeln!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}pt" height="{h}pt" viewBox="0 0 {w} {h}" font-family="'DejaVu Sans', Helvetica, Arial, sans-serif" font-size="9.5" fill="#1a1a1a">
<rect width="{w}" height="{h}" fill="#fff"/>
<text x="{ml}" y="{}" fill="#555">Averaging, m = 16. Points: medians; bars: IQR over retained steps and seeds.</text>
<text transform="translate(11 {}) rotate(-90)" text-anchor="middle">cos(Δp, −g)</text>"##,
        mt + ph + 46.0,
        mt + ph / 2.0
    );
    for ((_, label, color, kind), lx) in BRANCHES.iter().zip([ml, 150.0, 300.0]) {
        marker(&mut s, *kind, lx + 4.0, mt + ph + 29.0, color);
        let _ = writeln!(s, r#"<text x="{}" y="{}">{label}</text>"#, lx + 11.0, mt + ph + 32.3);
    }
    for (i, (title, steps)) in PHASES.iter().enumerate() {
        let left = ml + if i == 0 { 0.0 } else { pw + gap };
        let _ = writeln!(
            s,
            r##"<text x="{}" y="{}" text-anchor="middle" font-weight="bold">{title}</text>
<rect x="{left}" y="{mt}" width="{pw}" height="{ph}" fill="none" stroke="#4a4a4a" stroke-width="0.7"/>"##,
            left + pw / 2.0,
            mt - 7.0
        );
        for (v, tick) in [(-1.0, "−1.0"), (-0.5, "−0.5"), (0.0, "0.0"), (0.5, "0.5"), (1.0, "1.0")] {
            let stroke = if tick == "0.0" { "#9a9a9a" } else { "#e3e3e3" };
            let _ = writeln!(
                s,
                r#"<line x1="{left}" x2="{}" y1="{yy}" y2="{yy}" stroke="{stroke}" stroke-width="0.6"/>"#,
                left + pw,
                yy = y(v)
            );
            if i == 0 {
                let _ = writeln!(s, r#"<text x="{}" y="{}" text-anchor="end">{tick}</text>"#, left - 4.0, y(v) + 3.3);
            }
        }
        for (center, (name, label)) in [42.0, 126.0, 210.0].into_iter().map(|c| left + c).zip(OPTIMIZERS) {
            let _ = writeln!(s, r#"<text x="{center}" y="{}" text-anchor="middle">{label}</text>"#, mt + ph + 13.0);
            for ((column, _, color, kind), dx) in BRANCHES.iter().zip([-13.0, 0.0, 13.0]) {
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
    }
    s.push_str("</svg>\n");
    s
}
