# aluxcat-interval

`aluxcat-interval` interprets [`aluxcat-category`](../../aluxcat-category) and [`aluxcat-num`](../../aluxcat-num) as interval analysis: concat's `Interval`. A morphism answers what its output can be, given what its input can be, so any term or `#[cat]` function can be bounded without running it on every input.

```rust
use aluxcat_interval::{IntervalCat, Iv};
use aluxcat_category::cat;

#[cat]
fn clamp(x: f64, low: f64, high: f64) -> f64 {
    x.max(low).min(high)
}

let input = Iv::pair(Iv::range(-10.0, 10.0), Iv::pair(Iv::range(0.0, 0.0), Iv::range(1.0, 1.0)));
assert_eq!(IntervalCat.clamp().bounds(input), Iv::range(0.0, 1.0));
```

A morphism `Interval<A, B>` maps the `Iv` bounding an `A` to the `Iv` bounding the `B`:

| Object | `Iv` |
|---|---|
| a number | `Range(lo, hi)` |
| `Bool` | `Truth { may_true, may_false }` |
| a product | `Pair` of the components' bounds |
| a coproduct | `Sum` of the bounds of each alternative it may hold |
| an array | `Array` of the components' bounds |
| a struct, an enum | its fields' or its alternatives' bounds |
| a function | `Fn`: the bounds it answers for each bounds of its argument |

| Morphism | Bounds |
|---|---|
| `f △ g` | each component's, separately |
| `add`, `sub`, `mul`, `min`, `max` | interval arithmetic |
| `recip`, `divide` | unbounded where the divisor's range holds zero |
| `exp`, `log`, `sqrt` | monotone, by the ends |
| `sin`, `cos` | by the ends and the peaks and troughs within |
| comparisons | true, false, or either, by how the ranges overlap |
| `curry f`, `apply` | `f` beside the first argument's bounds, as a function; that function on the argument's bounds |
| `if_then_else`, `f ▽ g` | the branch a certain condition takes, or the hull of both |

Its tests state soundness against the functions themselves: every value a converted function answers for a sampled input within the bounds lies within the bounds it answers.

Interval analysis forgets how components relate. `x * x` over `[-1, 2]` is bounded as the product of two independent ranges, `[-2, 4]`, and an uncertain condition takes the hull of both branches.

Numbers are analyzed as `f64`: `Num`, `Fractional`, `Floating`, and `MinMax` are stated for `f64`.
