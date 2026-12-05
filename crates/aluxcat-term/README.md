# aluxcat-term

`aluxcat-term` interprets [`aluxcat-category`](../../aluxcat-category) as its own syntax: concat's `Syntactic`. A morphism is the term that states it, so it can be compared, printed, and written down and read back.

```rust
use aluxcat_category::{CartesianExt as _, Compose as _};
use aluxcat_term::TermCat;

let cat = TermCat;
let twice = cat.compose(cat.swap::<u16, u8>(), cat.swap::<u8, u16>());

assert_eq!(twice.to_string(), "(exr △ exl) ∘ (exr △ exl)");
```

| Object | `TermCat` |
|---|---|
| `Hom<A, B>` | `Typed<A, B>`: a `Term` at the objects it relates |
| `Prod<A, B>` | `(A, B)` |
| `Coprod<A, B>` | `alux_shape::Sum2<A, B>` |
| `Exp<A, B>` | `fn(A) -> B` |
| `Unit` | `()` |

Every object is admitted, since nothing is run. A constant is written as its `Debug`, so `Constant` admits a `Debug` value.

`at i` and `[f₀, …]` from `aluxcat-array` are written as such. `delay a₀` and `feedback c₀ f` from `aluxcat-traced` are written prefix, like `curry`.

A term prints in the binding strengths Haskell gives `.` (9), `&&&` (3), and `|||` (2), as `∘`, `△`, and `▽`. A `Term` is `serde` data: written in one host and read in another.

A term is not run, so `TermCat` has no `Denote` and states no law of its own. Its tests pin what each term writes as.

Composition is associative, so a chain of compositions is printed without parentheses: `sqrt ∘ add ∘ (…)`.
