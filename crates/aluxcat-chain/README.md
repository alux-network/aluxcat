# aluxcat-chain

`ChainCat<K>` interprets the categorical vocabulary as chains over `K`, concat's `Chain`: a morphism is the sequence of `K`'s primitives it composes, first applied first, beside the morphism of `K` they compose to. `links` lists the sequence (concat's `toList`) and `eval` answers the morphism (`evalChain`).

| Morphism | Links |
|---|---|
| `id` | none |
| `g ∘ f` | `f`'s, then `g`'s |
| `f △ g` | `dup`, then `f`'s under `first` and `g`'s under `second` |
| `f ▽ g` | `f`'s under `left` and `g`'s under `right`, then `jam` |
| `[f₀, …]` | `copy N`, then each component's under its index |
| a primitive, `const b`, `at i` | itself |

```rust ignore
ChainCat(FnCat).magnitude().to_string();   // dup; first (dup); first (first (exl)); …; add; sqrt
```
