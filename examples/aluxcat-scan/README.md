# aluxcat-scan

Inclusive prefix sums of 8 points written as ordinary Rust, after concat's scan examples. `src/scan.rs` states `serial8`, each sum the one before it plus the next point, and `scan8`, Sklansky's parallel scan: the halves scanned side by side, the left total added to each sum of the right, each size from the one below it.

| Category | `serial8` | `scan8` |
|---|---|---|
| plain Rust, `FnCat` | the prefix sums | the same prefix sums |
| `CircuitCat` | 7 adders, 7 deep | 12 adders, 3 deep |

Both functions mean the same sums. Their circuits differ in what the source states: the serial scan chains every adder, the parallel one spends 5 more adders to cut the longest chain from `n - 1` to `log₂ n`.

```sh
cargo run -p aluxcat-scan
cargo run -p aluxcat-scan | sed -n '/^digraph/,/^}/p' | dot -Tsvg > scan8.svg
```

It depends on the [`aluxcat`](../../aluxcat) facade alone.
