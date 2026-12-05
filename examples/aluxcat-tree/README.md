# aluxcat-tree

Shaped data after concat's `RBin` and `Nat`: a perfect binary tree is a leaf, `f64`, or a pair of trees of one depth, so a tree is an object of every category with products and its size is the type-level constant `Size::SIZE`. `Scan` is the work-efficient parallel scan, built by recursion over the tree's type: both halves scanned at once and the right half's prefixes shifted by the left half's total, so its circuit is logarithmically deep.

Run it with `cargo run -p aluxcat-tree`.
