# aluxcat-macros

`aluxcat-macros` compiles Rust functions to categories. `#[cat]` is concat's `toCcc`: it converts an ordinary function to its morphism over the [`aluxcat-category`](../../aluxcat-category) and [`aluxcat-num`](../../aluxcat-num) algebras, so the one definition can be run, written down, or handed to any other interpreter.

```rust ignore
use aluxcat_category::Denote as _;
use aluxcat_fn::FnCat;
use aluxcat_category::cat;
use aluxcat_term::TermCat;

#[cat]
fn square_plus(x: f64, y: f64) -> f64 {
    x * x + y
}

assert_eq!(square_plus(3.0, 1.0), 10.0);
assert_eq!(FnCat.denote(&FnCat.square_plus(), (3.0, 1.0)), 10.0);
assert_eq!(TermCat.square_plus().to_string(), "add ∘ (mul ∘ (exl △ exl) △ exr)");
```

The function stays as it is. Beside it the macro states two items:

- `SquarePlusOk`, concat's `Ok` constraint made nameable: a trait whose supertraits are exactly the operations the body uses, at the objects it uses them, with a blanket impl.
- `SquarePlusCat`, an extension whose method `square_plus(&self)` answers the morphism from the parameters' product to the result, for any `This: SquarePlusOk`.

A call site needs `alux-ext`, `aluxcat-category`, and `aluxcat-num` as dependencies, `aluxcat-rep` and `alux-shape` for structs and enums, and `aluxcat-traced` for stateful functions.

## Conversion

The body is converted against its environment, the product of the parameters nested to the right, as Conal Elliott's `convert` does:

| Rust | Morphism |
|---|---|
| a variable | the projections that reach it (`exl`, `exr`) |
| `let x = e; body` | `body ∘ (id △ e)`, over the environment extended with `x` |
| `a + b`, `a < b`, `a && b`, … | the primitive after `a △ b` |
| `-a`, `!a` | `negate`, `not` after `a` |
| `if c { a } else { b }` | `if_then_else ∘ (c △ (a △ b))` |
| `(a, b)`, `p.0`, `p.1` | `a △ b`, `exl`, `exr` |
| `let f = \|y: T\| e; … f(a)` | inlined: `e` over the closure's defining environment extended with `y`, after (the projection there △ `a`), as concat's plugin beta-reduces |
| `\|y: T\| e` as a value | `curry e`, over the environment extended with `y` |
| `f(a)`, `f` a closure value | `apply ∘ (f △ a)` |
| `g(a, b)`, `g` a `#[cat]` function | `g`'s morphism after `a △ b`, admitted by `GOk` |
| a literal | `constant` |
| a constant, `PI` or `core::f64::consts::FRAC_1_SQRT_2` | `constant` of the type beside it |
| `.sqrt()`, `.exp()`, `.ln()`, `.sin()`, `.cos()`, `.recip()` | the `Floating`/`Fractional` primitive |
| `.min(b)`, `.max(b)` | `min`, `max` after `a △ b` (concat's `MinMaxCat`) |

Four of concat's `AltCat` rewrites apply as the term is built: `id ∘ f = f ∘ id = f`, `exl △ exr = id`, and `exl ∘ (f △ g) = f`, `exr ∘ (f △ g) = g`, the last two also through a composition ending in a projection, `(h ∘ exl) ∘ (f △ g) = h ∘ f`. The `Ok` trait states only the operations the rewritten term still calls, plus the classes owning the objects it names, so `#[cat] fn negated(x: f64) -> f64 { -x }` needs `Num<f64>` and no `Identity`.

## Calls

A body calls another `#[cat]` function by its path: `geometry::dot(x, y, x, y)`. The caller requires the callee's `Ok` trait, so it inherits the callee's interface without restating it, and calls the callee's extension (`geometry::DotCat`). A generic callee is called with its types: `cube::<f64>(x)`. A call states no type of its own, so its result takes the type beside it or the stated one; otherwise bind it with `let v: T = g(…);`.

## Objects

The macro has no type inference. It types each subterm from what is written:
- a parameter's type is its object
- `bool` is the carrier's `Bool`, and a tuple is its product
- an operator's operands share one type, read from whichever operand states it
- an unsuffixed literal, or a call, takes the type of the operand beside it, or of the stated result
- a closure's parameter states its type
- a struct literal's fields take the types the struct declares

A literal whose type is not stated by any of these needs a suffix: `2.0_f64`. An argument of a call to another `#[cat]` function has no type beside it, so a literal there always needs one: `scaled(v, 2.0_f64)`.

A generic function converts at every type it is used at: `#[cat] fn cube<T>(x: T) -> T` answers `cat.cube::<f64>()`. The function's own bounds are Rust's, so the morphism leaves them out.

A literal `true` or `false` is `aluxcat_num::Truth`, the carrier's truth value.

## Arrays

An array type with a literal length, `[f64; 3]`, is the carrier's `Arr`, from [`aluxcat-array`](../../aluxcat-array). The length is known where the macro runs, so array forms unroll into `project` and `tabulate`:

| Rust | Morphism |
|---|---|
| `[e₀, e₁, …]` | `[e₀, e₁, …]`, the tabulation |
| `xs[2]` | `at 2 ∘ xs` |
| `let ys: [T; N] = std::array::from_fn(\|i\| e)` | `[e[i := 0], …, e[i := N-1]]`: the index is a literal in each component, so `xs[i]` is a projection |
| `xs.map(\|x\| e)` | `[e ∘ (id △ at 0 ∘ xs), …]`, each component bound to `x` as `let` binds |
| `xs.into_iter().sum()` | `at 0 ∘ xs + at 1 ∘ xs + …` |

```rust ignore
#[cat]
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    let products: [f64; 3] = std::array::from_fn(|i| a[i] * b[i]);
    products.into_iter().sum()
}
```

A `from_fn` states its array type beside it, and its index is used only to index. A call site needs `aluxcat-array`.

## Stateful functions

A function whose last parameter is marked `#[state(initial)]` and which answers `(output, next state)` is the step of a synchronous program. As plain Rust it stays that step, with the attribute removed. Its morphism is [`aluxcat-traced`](../../aluxcat-traced)'s `feedback initial step`, from the other parameters to the output, so it runs as a state machine in [`aluxcat-mealy`](../../crates/aluxcat-mealy) and is drawn with a state register in [`aluxcat-circuit`](../../crates/aluxcat-circuit):

```rust ignore
#[cat]
fn running_sum(x: i64, #[state(0)] total: i64) -> (i64, i64) {
    let sum = total + x;
    (sum, sum)
}
// TermCat.running_sum(): feedback 0 ((exr △ exr) ∘ (id △ add ∘ (exr △ exl)))
```

`initial` is a value of the state's type.

## Structs

`#[cat]` on a struct with named fields, beside `#[derive(alux_shape::Shape)]`, states a morphism per field and one making the struct, each built from `aluxcat-rep`'s `repr_fields`/`abst_fields`:

| Item | Morphism |
|---|---|
| `point_x` for field `x` of `Point` | `Point → x`'s type, a projection after `repr` |
| `point_new` | the fields, by name in alphabetical order, `→ Point`: `abst` after putting them in declared order |
| `PointXField` | the type alias of `x`, which a body reading `p.x` with no type beside it takes |

A path whose last segment is in upper case, `PI` or `FRAC_1_SQRT_2`, is read as a constant unless the body binds it, so a unit variant of an enum is written in camel case.

In a body, `p.x` is `point_x` after `p`, and `Point { y: …, x: … }` is `point_new` after the fields, in any order.

## Enums

`#[cat]` on an enum whose variants carry one value or none, beside `#[derive(alux_shape::Shape)]`, states:

| Item | Morphism |
|---|---|
| `signal_level` for `Signal::Level` | the payload `→ Signal`: `abst` after the variant's injection |
| `signal_alternatives` | `Signal →` its payloads' coproduct in alphabetical order: `repr`, then each alternative injected where it sorts |
| `SignalLevelPayload` | the type alias of the payload, `()` for a variant with none |

In a body, `Signal::Level(e)` and `Signal::Off` are the variant's morphism after `e` or after `const ()`. A `match` names every variant once, in any order, with no guard and no `_` arm, and is converted as concat converts `case`: `(branch₁ ▽ (branch₂ ▽ …)) ∘ distl… ∘ (id △ alternatives ∘ e)`, each branch over the environment extended with its payload.

## Gold tests

`tests/gold.rs` ports the first-order cases of concat's `BasicTests`: each function's term and circuit are pinned in `tests/gold/<name>.txt`, and its morphism is run against the plain function. `UPDATE_GOLD=1` rewrites the files after an intended change.
