# aluxcat-mealy

`aluxcat-mealy` interprets [`aluxcat-traced`](../../aluxcat-traced) with [`aluxcat-category`](../../aluxcat-category) and [`aluxcat-num`](../../aluxcat-num) as Mealy machines: concat's synchronous `Mealy` category. A morphism is a machine that answers one output per input and keeps state between steps; `RunSeq` runs one over a stream.

```rust
use aluxcat_category::{Compose as _, Fork as _};
use aluxcat_mealy::MealyCat;
use aluxcat_num::Num as _;
use aluxcat_traced::{Delay as _, Feedback as _, RunSeq as _};

let cat = MealyCat;
let running_sum = cat.feedback(0_i64, cat.fork(cat.add(), cat.add()));
assert_eq!(cat.run(&running_sum, vec![1, 2, 3, 4]), [1, 3, 6, 10]);

let late = cat.compose(running_sum, cat.delay(100));
assert_eq!(cat.run(&late, vec![1, 2, 3]), [100, 101, 103]);
```

`Mealy<A, B>` is the way to start a machine, so each run starts from the initial state. Every stateless primitive is the function [`aluxcat-fn`](../aluxcat-fn) states for it, run each step. `compose` and `fork` run both machines each step, `join` runs the machine of the alternative held, a tabulation runs every machine, `delay` is a register, and `feedback` holds the state between steps.

It obeys `DelayLaws`, `FeedbackLaws`, and `StreamCategoryLaws`, all over whole streams, so machines with state are compared run against run. `Denote` answers a fresh machine's first step.

## Stateful functions

A `#[cat]` function whose last parameter is marked `#[state(initial)]`, answering `(output, next state)`, is the step of a machine, and its morphism is `feedback initial step`:

```rust ignore
#[cat]
fn running_sum(x: i64, #[state(0)] total: i64) -> (i64, i64) {
    let sum = total + x;
    (sum, sum)
}

assert_eq!(MealyCat.run(&MealyCat.running_sum(), vec![1, 2, 3, 4]), [1, 3, 6, 10]);
```

Its tests run each such machine against its plain step function folded over the same stream.

A closure used as a value is a `Function`. `curry f` answers, at each step, a function that steps `f`'s machine each time it is applied, so a step applying it once is a step of `f`.
