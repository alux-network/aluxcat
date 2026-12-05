//! Scans a tree of eight leaves, run and drawn as a circuit.

mod tree;

use aluxcat_category::Denote as _;
use aluxcat_circuit::CircuitCat;
use aluxcat_fn::FnCat;
use tree::{Scan, Size};

/// A tree of depth 3: `RBin 3`.
type Tree8 = (((f64, f64), (f64, f64)), ((f64, f64), (f64, f64)));

/// Adders in a circuit, and how many deep its longest path of them is.
fn adders(graph: &aluxcat_circuit::Graph) -> (usize, usize) {
    let nodes = graph.nodes();
    let mut depth = vec![0; nodes.len()];
    for (n, node) in nodes.iter().enumerate() {
        let below = node.inputs.iter().filter(|port| port.node < n).map(|port| depth[port.node]).max().unwrap_or(0);
        depth[n] = below + usize::from(node.label == "+");
    }
    (nodes.iter().filter(|node| node.label == "+").count(), depth.into_iter().max().unwrap_or(0))
}

fn main() {
    let tree: Tree8 = (((1.0, 2.0), (0.5, -1.0)), ((4.0, 0.0), (0.25, -3.0)));
    println!("a tree of {} leaves: {tree:?}", Tree8::SIZE);
    let scan = Scan::<Tree8>::scan(&FnCat);
    println!("exclusive prefix sums and total: {:?}", FnCat.denote(&scan, tree));
    let (count, depth) = adders(&Scan::<Tree8>::scan(&CircuitCat).graph());
    println!("as a circuit: {count} adders, {depth} deep");
}

#[cfg(test)]
// The leaves are dyadic, so every order of adding them gives the same sums exactly.
#[allow(clippy::float_cmp)]
mod tests {
    use super::{Tree8, adders};
    use crate::tree::{Scan, Size};
    use aluxcat_category::Denote as _;
    use aluxcat_circuit::CircuitCat;
    use aluxcat_fn::FnCat;

    #[test]
    fn the_scan_is_the_exclusive_prefix_sums() {
        let tree: Tree8 = (((1.0, 2.0), (0.5, -1.0)), ((4.0, 0.0), (0.25, -3.0)));
        let want = (((0.0, 1.0), (3.0, 3.5)), ((2.5, 6.5), (6.5, 6.75)));
        assert_eq!(FnCat.denote(&Scan::<Tree8>::scan(&FnCat), tree), (want, 3.75));
        assert_eq!(Tree8::SIZE, 8);
    }

    #[test]
    fn the_scan_is_logarithmically_deep() {
        let (_, depth) = adders(&Scan::<Tree8>::scan(&CircuitCat).graph());
        assert_eq!(depth, 3, "one adder deep per level of the tree");
    }
}
