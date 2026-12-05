# aluxcat-traced

`aluxcat-traced` states delay and feedback as morphisms of an [`aluxcat-category`](../aluxcat-category) category: the vocabulary of synchronous programs, whose morphisms run step by step and keep state between steps. It is concat's `DelayCat` and `LoopCat`, made causal: in a strict language, a value can be fed back only through a delay.

| Trait | Morphism | concat |
|---|---|---|
| `Delay<A>` | `delay a₀: A → A`, answering `a₀` first, then each input one step late | `DelayCat` |
| `Feedback<A, B, C>` | `feedback c₀ f: A → B` for `f: A × C → B × C`, the state `C` starting at `c₀` | `LoopCat` |
| `RunSeq<A, B>` | the stream function a morphism runs, which the laws are stated through | |

A running sum is the feedback of adding the input to the state, answering the sum and keeping it:

```rust
use alux_ext::ext;
use aluxcat_category::{Cartesian, Fork};
use aluxcat_num::Num;
use aluxcat_traced::Feedback;

#[ext(name = RunningSumExt)]
pub impl<This> This
where
    This: Cartesian,
{
    fn running_sum(&self) -> This::Hom<i64, i64>
    where
        This: Feedback<i64, i64, i64> + Num<i64> + Fork<<This as Cartesian>::Prod<i64, i64>, i64, i64>,
    {
        self.feedback(0, self.fork(self.add(), self.add()))
    }
}
```

A `#[cat]` function with a `#[state(initial)]` parameter states the step of such a program and converts to its feedback; see [`aluxcat-macros`](../macros/aluxcat-macros).

## Laws

| Suite | Law |
|---|---|
| `DelayLaws` | `delay a₀` over `xs` answers `a₀` and then `xs` but its last |
| `StreamCategoryLaws` | `id ∘ f = f ∘ id = f`, associativity, and `exl ∘ (f △ g) = f`, `exr ∘ (f △ g) = g`, over whole runs |
| `FeedbackLaws` | `feedback c₀ (f × id) = f`: state passed on unread changes nothing; `feedback a₀ swap = delay a₀` |

## Stream combinators

`SynchronousExt` derives concat's `Synchronous` combinators from feedback. `scanl(b₀, f)` answers, at each step, `f (b, a)` of the previous answer `b` (at first `b₀`) and the input `a`: `feedback b₀ (dup ∘ f ∘ swap)`. Running sums are `scanl(0, add)`, running maxima `scanl(-∞, max)`. Running a morphism over a list of inputs, concat's `sapply`, is `RunSeq::run`.
