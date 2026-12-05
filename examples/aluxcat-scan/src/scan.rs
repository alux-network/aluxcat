//! Inclusive prefix sums of 8 points: serially, and by Sklansky's parallel scan, each size from the one below it.

use aluxcat::cat;
use aluxcat::circuit::Graph;

/// Each sum is the one before it plus the next point: 7 adders, 7 deep.
#[cat]
pub fn serial8(x: [f64; 8]) -> [f64; 8] {
    let s1: f64 = x[0] + x[1];
    let s2: f64 = s1 + x[2];
    let s3: f64 = s2 + x[3];
    let s4: f64 = s3 + x[4];
    let s5: f64 = s4 + x[5];
    let s6: f64 = s5 + x[6];
    let s7: f64 = s6 + x[7];
    [x[0], s1, s2, s3, s4, s5, s6, s7]
}

#[cat]
pub fn scan2(x: [f64; 2]) -> [f64; 2] {
    [x[0], x[0] + x[1]]
}

/// The halves scanned side by side, the left total added to each sum of the right.
#[cat]
pub fn scan4(x: [f64; 4]) -> [f64; 4] {
    let l: [f64; 2] = scan2([x[0], x[1]]);
    let r: [f64; 2] = scan2([x[2], x[3]]);
    [l[0], l[1], l[1] + r[0], l[1] + r[1]]
}

/// The halves scanned side by side, the left total added to each sum of the right: 12 adders, 3 deep.
#[cat]
pub fn scan8(x: [f64; 8]) -> [f64; 8] {
    let l: [f64; 4] = scan4([x[0], x[1], x[2], x[3]]);
    let r: [f64; 4] = scan4([x[4], x[5], x[6], x[7]]);
    [l[0], l[1], l[2], l[3], l[3] + r[0], l[3] + r[1], l[3] + r[2], l[3] + r[3]]
}

/// The adders a circuit draws, and the most of them on any path from an input to an output.
pub fn adders(graph: &Graph) -> (usize, usize) {
    let nodes = graph.nodes();
    let mut depth = vec![0; nodes.len()];
    for (n, node) in nodes.iter().enumerate() {
        let below = node.inputs.iter().filter(|port| port.node < n).map(|port| depth[port.node]).max().unwrap_or(0);
        depth[n] = below + usize::from(node.label == "+");
    }
    (nodes.iter().filter(|node| node.label == "+").count(), depth.into_iter().max().unwrap_or(0))
}

#[cfg(test)]
// The points are dyadic, so every order of adding them gives the same sums exactly.
#[allow(clippy::float_cmp)]
mod tests {
    use super::{Scan8Cat as _, Serial8Cat as _, adders, scan8, serial8};
    use aluxcat::category::Denote as _;
    use aluxcat::circuit::CircuitCat;
    use aluxcat::function::FnCat;

    const POINTS: [f64; 8] = [1.0, 2.0, 0.5, -1.0, 4.0, 0.0, 0.25, -3.0];

    #[test]
    fn both_scans_are_prefix_sums() {
        let want = [1.0, 3.0, 3.5, 2.5, 6.5, 6.5, 6.75, 3.75];
        assert_eq!(FnCat.denote(&FnCat.serial8(), POINTS), want);
        assert_eq!(FnCat.denote(&FnCat.scan8(), POINTS), want);
        assert_eq!((serial8(POINTS), scan8(POINTS)), (want, want));
    }

    #[test]
    fn the_parallel_scan_trades_adders_for_depth() {
        assert_eq!(adders(&CircuitCat.serial8().graph()), (7, 7));
        assert_eq!(adders(&CircuitCat.scan8().graph()), (12, 3));
    }
}
