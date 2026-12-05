# aluxcat-demand

`DemandCat` interprets the categorical vocabulary as strictness analysis, concat's `Demand`: a morphism from `A` to `B` answers, for a `Demand` on its output, the demand it makes on its input. It runs backward, so `needs` reads what a function's result requires of its arguments without running it.

A `Demand` is `Nothing`, `All`, or a demand on each component of a pair, alternative of a sum, or component of an array.

| Morphism | Demand on the input, for `d` on the output |
|---|---|
| `g ∘ f` | what `f` needs for what `g` needs |
| `exl`, `exr` | `d` on its side, nothing on the other |
| `f △ g` | what either needs, their least upper bound |
| `const b`, `it` | nothing |
| `f ▽ g` | each alternative what its branch needs |
| `at i`, `[f₀, …]` | `d` at `i`; what any component needs |
| `if` | the condition, and `d` of both alternatives |
| a primitive | all of its input when any of its output is needed |

```rust ignore
#[cat]
fn first_doubled(x: f64, y: f64) -> f64 { x + x }

DemandCat.first_doubled().needs(Demand::All);   // Pair(All, Nothing): `y` is never read
```
