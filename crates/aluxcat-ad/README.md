# aluxcat-ad

`aluxcat-ad` is automatic differentiation as a category, after Conal Elliott's *The Simple Essence of Automatic Differentiation*. A morphism of `Ad<K>` maps `a` to `f a` and the derivative of `f` at `a`, a morphism of the derivative category `K`. Composition is the chain rule, so any term over [`aluxcat-category`](../../aluxcat-category) and [`aluxcat-num`](../../aluxcat-num), and any `#[cat]` function, is differentiated by interpreting it here.

```rust
use aluxcat_ad::{Ad, Dual};
use aluxcat_fn::FnCat;
use aluxcat_category::cat;

#[cat]
fn magnitude(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

// Forward mode: the derivative is a linear function, applied to a direction.
let d = Ad(FnCat).magnitude().derivative((3.0, 4.0));
assert!((d.call((1.0, 0.0)) - 0.6).abs() < 1e-12);

// Reverse mode: the derivative is the transposed linear function, the whole gradient at once.
let gradient = Ad(Dual(FnCat)).magnitude().derivative((3.0, 4.0)).call(1.0);
assert!((gradient.0 - 0.6).abs() < 1e-12 && (gradient.1 - 0.8).abs() < 1e-12);
```

## Derivative categories

| `K` | Derivative of `f: A → B` at `a` | Mode |
|---|---|---|
| `FnCat` | a linear `Function<A, B>` | forward |
| `Dual<FnCat>` | its transpose, a `Function<B, A>` | reverse |

`Dual<K>` is the opposite of `K`: a morphism `A → B` is a morphism of `K` from `B` to `A`. Composition reverses, `exl` becomes "put the sensitivity on the left, zero on the right", and a fork's transpose sums what its two branches send back: `jam ∘ (fᵀ × gᵀ)`. That sum needs `+` at product objects, which `aluxcat_fn::Additive` states componentwise.

`K` needs the category vocabulary and [`aluxcat-linear`](../../aluxcat-linear)'s `Zero`, `Scale`, and `Jam`, with Rust tuples as its products.

## Derivatives of the primitives

| Primitive | Derivative at the input |
|---|---|
| `exl`, `exr`, `id` | themselves (they are linear) |
| `f △ g` | `f′ △ g′` |
| `const b`, comparisons, connectives | `zero` |
| `add` | `jam` |
| `sub` | `jam ∘ (id × scale (-1))` |
| `mul` at `(a, b)` | `jam ∘ (scale b × scale a)` |
| `negate` | `scale (-1)` |
| `recip` at `a` | `scale (-1/a²)` |
| `divide` at `(a, b)` | `jam ∘ (scale (1/b) × scale (-a/b²))` |
| `exp`, `log`, `sqrt`, `sin`, `cos` at `a` | `scale` by `eᵃ`, `1/a`, `1/(2√a)`, `cos a`, `-sin a` |
| `if_then_else` at `(c, (a, b))` | the projection of the alternative `c` chooses |

The values of `Ad<K>` are what `FnCat` answers, and its tests run the category, arithmetic, and order laws on them. Derivatives are checked against the closed forms calculus states for converted functions.

An array is its own tangent too: `at i` and a tabulation are linear, so each is its own derivative. In reverse mode the transpose of `at i` puts a sensitivity at `i` and zero elsewhere, and the transpose of a tabulation sums what each component sends back, so the gradient of `a · b` with respect to `a` comes back as the array `b`.

A struct is its own tangent: `repr_fields` and `abst_fields` are linear, so their derivatives are themselves, and in reverse mode a gradient with respect to a struct comes back as that struct. Reverse mode sums such gradients, so the struct states `Additive`.

A coproduct is differentiated on the alternative it holds, as `if` is: `inl` and `inr` are their own derivatives, `join`'s is the branch taken after `aluxcat-linear`'s `unl` or `unr`, and `distl`'s puts the pair on the alternative held. In reverse mode `inl` and `unl` are each other's transposes. An enum is its own tangent, like a struct, and states `Additive` (with a zero) for reverse mode. Changes of two different alternatives do not sum, which `Sum2`'s `Additive` reports by panicking.

A closure bound by `let` and applied is inlined by `#[cat]`, so it differentiates through its body with no higher-order term.

A closure used as a value, not applied where it is bound, is `curry` and `apply`. In forward mode (`Ad<FnCat>`) a function object is a differentiable function, and its tangent is the change of its values point by point: `apply` at `(f, a)` changes by the change of `f` at `a` plus `f`'s derivative at `a` of the change of `a`, and `curry f` at `a` changes, at every `b`, by `f`'s derivative in `a` alone.

In reverse mode (`Ad<Dual<FnCat>>`) a function object is an `Applied`: the differentiable function, and as its cotangent the sensitivities sent back at the points it was applied, summed as a formal sum. `apply` at `(f, a)` sends `db` back to `f` as the sensitivity `(a, db)` and to `a` through `f`'s transposed derivative, and `curry f` at `a` sends each sensitivity `(b, dc)` back to `a` through `f`'s transposed derivative at `(a, b)`, summed.

## Gradient descent

concat's `GradientDescent`: `DescentExt` on a function differentiated in reverse mode, `Diff<A, f64, Function<f64, A>>`, answers its `gradient` at a point and moves along it, `minimize` and `maximize`, until a step changes nothing or a step limit is reached. `chase_n`, `chase_l`, and `fix_n` are the fixed-point iterations underneath, over any `A` that is `Additive` and `Scaled`.

```rust ignore
let low = Ad(Dual(FnCat)).bowl().minimize(0.1, (0.0, 0.0), 10_000);
```
