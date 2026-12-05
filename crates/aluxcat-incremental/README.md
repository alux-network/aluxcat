# aluxcat-incremental

`aluxcat-incremental` interprets [`aluxcat-category`](../../aluxcat-category) and [`aluxcat-num`](../../aluxcat-num) as incremental computation: concat's `Incremental`. A morphism answers its value at an input and how that value changes for a change of the input, so a result can be kept up to date as its input moves, without recomputing it.

```rust
use aluxcat_incremental::IncCat;
use aluxcat_category::cat;

#[cat]
fn area(w: i64, h: i64) -> i64 {
    w * h
}

let (value, propagate) = IncCat.area().at((3, 4));
assert_eq!(value, 12);
assert_eq!(propagate((1, 0)), 4); // one wider: four more
assert_eq!(IncCat.area().update((3, 4), (2, -1)), 15);
```

It has the shape of [`aluxcat-ad`](../aluxcat-ad): composition chains the changes as AD chains derivatives. Unlike a derivative, a change here is finite and the change it answers is exact. `Δ(a · b)` is `a·db + b·da + da·db`, not `a·db + b·da`.

| Primitive | Change of the output |
|---|---|
| `id`, `exl`, `exr`, `f △ g`, `f ∘ g` | structural: the changes, routed and chained |
| `const b` | none |
| `add`, `sub`, `negate`, `not`, `xor` | the inputs' changes, combined the same way |
| `mul` | `a·db + b·da + da·db` |
| comparisons, `and`, `or`, `if_then_else`, `min`, `max`, `recip`, `divide`, `Floating` | recomputed: the change between the values before and after |

`Change` states how a value changes: a number by a difference, keeping it by `between(v, v)`, a truth by whether it flips (`xor`), a pair or an array by its components' changes. `at i` and tabulations route changes as projections and forks do. Its tests state the update law for converted functions: applying the change a morphism answers to its value is its value at the changed input, exactly on integers and to rounding on floats.

A closure used as a value is a `Function`, which is also its own change: a function changes by being replaced (`Is`) or not at all (`Same`). `apply` propagates the argument's change through a kept function, and answers the change between the old result and the replacing function's at the changed argument otherwise. `curry f` replaces its function whenever its first argument changes.

A coproduct is a `Choice`: `Left` or `Right`, which is also its own change. A change of the alternative a value holds is that alternative's change; the other alternative is a switch to it, held as is; `Same` keeps either. `join` propagates a change through the branch held and recomputes the other branch on a switch, and `distl` carries the pair along. A struct changes by a struct of its fields' changes. An enum changes by the same rule as a `Choice`, and states `Change` for it, as a struct states `Additive` for reverse-mode AD.
