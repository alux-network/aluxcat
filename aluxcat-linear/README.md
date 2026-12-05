# aluxcat-linear

`aluxcat-linear` states the linear maps derivatives are made of, as morphisms of an [`aluxcat-category`](../aluxcat-category) category. A category that also states these can serve as the derivative category of automatic differentiation: [`aluxcat-ad`](../crates/aluxcat-ad) pairs each value with a morphism of it.

| Trait | Morphism | concat |
|---|---|---|
| `Zero<A, B>` | `zero: A ⊸ B` | `zeroV`, `const zero` |
| `Scale<S>` | `scale s: S ⊸ S` | `scale` |
| `Jam<A>` | `jam: A × A ⊸ A` | `jamP` |
| `Unl<A, B>`, `Unr<A, B>` | `unl: A + B ⊸ A`, `unr: A + B ⊸ B`, zero off the alternative | |

With products, these state every derivative the scalar primitives need. For example, the derivative of multiplication at `(a, b)` is `jam ∘ (scale b × scale a)`.

## Laws

| Suite | Law |
|---|---|
| `ZeroLaws` | `zero` answers the same for every input |
| `ScaleLaws` | `scale s ∘ scale t = scale (s * t)` |
| `JamLaws` | `jam ∘ (id △ zero) = id` |
| `UnjectLaws` | `unl ∘ inl = id`, `unr ∘ inr = id` |
