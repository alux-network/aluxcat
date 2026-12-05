# aluxcat-array

`aluxcat-array` states fixed-size arrays as objects of an [`aluxcat-category`](../aluxcat-category) category: concat's indexed products. The carrier owns `Indexed::Arr<A, N>`, `N` components of `A`, and two primitives relate it to its components.

| Trait | Morphism | concat |
|---|---|---|
| `Project<A, N>` | `at i: Arr<A, N> → A`, the component at `i` | `exF`, indexing |
| `Tabulate<A, B, N>` | `[f₀, …, fₙ₋₁]: A → Arr<B, N>`, each morphism on the same input | the fork of `N`, `forkF` |

Everything else about arrays at a known length is these two unrolled: mapping is a tabulation of each component's morphism after its projection, and a sum is the sum of the projections. [`aluxcat-macros`](../macros/aluxcat-macros) unrolls array literals, `xs[i]`, `xs.map(…)`, `from_fn(…)`, and `.into_iter().sum()` this way, as concat's plugin inlines at a fixed size.

```rust
use alux_ext::ext;
use aluxcat_array::{Indexed, Project, Tabulate};
use aluxcat_category::Category;

/// An array of two, reversed: `[at 1, at 0]`.
#[ext(name = ReversedExt)]
pub impl<This> This
where
    This: Category,
{
    fn reversed<A>(&self) -> This::Hom<This::Arr<A, 2>, This::Arr<A, 2>>
    where
        This: Project<A, 2> + Tabulate<<This as Indexed>::Arr<A, 2>, A, 2>,
    {
        self.tabulate([self.project(1), self.project(0)])
    }
}
```

The functor structure is derived this way as `ArrayExt` terms:

| Term | concat | Unrolled |
|---|---|---|
| `fmap f` | `FunctorCat` | `[f ∘ at 0, …, f ∘ at N-1]` |
| `point` | `PointedCat` | `[id, …, id]` |
| `zip_with f` | `ZipCat` | `[f ∘ (at 0 ∘ exl △ at 0 ∘ exr), …]` |

## Laws

| Suite | Law |
|---|---|
| `ArrayLaws<…, N>` | `at i ∘ [f₀, …] = fᵢ`, and `[at 0, …, at N-1] = id` |
