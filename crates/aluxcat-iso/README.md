# aluxcat-iso

`IsoCat<K>` is the category of isomorphisms over `K`, concat's `Isomorphism`: a morphism is an `Iso`, a morphism of `K` and its inverse. Composition composes both directions, the inverse in the opposite order, so every composite of isomorphisms is one.

| Isomorphism | Forward, inverse |
|---|---|
| `id` | `id`, `id` |
| `g ∘ f` | `g ∘ f`, `f⁻¹ ∘ g⁻¹` |
| `inv f` | `f⁻¹`, `f` |
| `involution f`, `negate` | `f`, `f` |
| `swap`, `cross f g` | the components exchanged, each side's isomorphism |
| `fields` | `repr`, `abst` of a struct |
| `via f g` | `g⁻¹ ∘ f ∘ g`: `f` carried along `g` |

Products only cross and swap: a fork copies its input, and copying has no inverse. `Denote` reads the forward direction.
