# aluxcat-fn

`aluxcat-fn` interprets [`aluxcat-category`](../../aluxcat-category) as Rust functions: the category a term means when it is run.

```rust
use aluxcat_category::{CartesianExt as _, Compose as _, Denote as _, Fork as _};
use aluxcat_fn::{FnCat, Function};

let cat = FnCat;
let double = Function::new(|x: i64| x * 2);
let negate = Function::new(|x: i64| -x);

// (double △ negate) then swap
let term = cat.compose(cat.swap(), cat.fork(double, negate));

assert_eq!(cat.denote(&term, 21), (-21, 42));
```

| Object | `FnCat` |
|---|---|
| `Hom<A, B>`, `Exp<A, B>` | `Function<A, B>`, a shared `Fn(A) -> B` |
| `Prod<A, B>` | `(A, B)` |
| `Coprod<A, B>` | `alux_shape::Sum2<A, B>` |
| `Unit` | `()` |
| `Bool` | `bool` |
| `Arr<A, N>` | `[A; N]` |

`Num`, `Order`, and the other `aluxcat-num` classes are Rust's operators at any type that has them. `Floating` is stated for `f32` and `f64`. `Fields` and `Alternatives` are `alux_shape::Product` and `Sum`, so any `#[derive(Shape)]` type is an object.

A morphism is the struct `Function<A, B>` rather than a bare `Rc<dyn Fn>` so that it can carry `Debug`, which law inputs need to name a failing case. It prints its type, `fn(i64) -> i64`.

Every object is `'static`. `fork` and `curry` copy their input, so they admit a `Clone` source, and `constant` a `Clone` value. These are the impls' bounds, nowhere else.

`Fields` and `Alternatives` answer the category's products and coproducts, which nest to the right, `(A, (B, C))` and `Sum2<A, Sum2<B, C>>`, while `alux_shape::Product` and `Sum` answer flat tuples and `SumN`. `Nest` and `NestSum` convert between the two, for structs of up to sixteen fields and enums of up to sixteen variants.

## Linear maps

`FnCat` states [`aluxcat-linear`](../../aluxcat-linear), so it serves as the derivative category of [`aluxcat-ad`](../aluxcat-ad). Linear maps sum and have a zero, which `Additive` states, concat's class of the same name:

| Method | Meaning |
|---|---|
| `zero()` | the value that changes nothing |
| `is_zero(&self)` | whether the value is it |
| `plus(self, other)` | the sum |

It is stated for numbers, arrays, (`xor`, with `false` as zero), `()`, pairs, and `Sum2`. A `Sum2` sums changes of one alternative and lets a zero change give way, and panics on changes of two different alternatives, which have no sum. `Zero`, `Unl`, and `Unr` answer `Additive::zero`, and `Jam` answers `plus`. A struct or enum whose gradient is taken in reverse mode states `Additive` itself.

The crate obeys every law suite of `aluxcat-category`, `aluxcat-num`, `aluxcat-rep`, `aluxcat-linear`, and `aluxcat-array`.
