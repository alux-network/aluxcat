# aluxcat-rep

`aluxcat-rep` states a data type as its representation: concat's `HasRep`/`RepCat`. A struct is its fields and an enum is the one alternative it carries, each as a pair of morphisms that are each other's inverse.

| Trait | `repr` | `abst` |
|---|---|---|
| `Fields<A, F>` | `repr_fields: A → F` | `abst_fields: F → A` |
| `Alternatives<A, S>` | `repr_alternative: A → S` | `abst_alternative: S → A` |

They are two traits where concat has one class because an interpreter states them from two sources. The function interpreter states them from [`alux-shape`](https://docs.rs/alux-shape)'s `Product` and `Sum`, (`into_fields`/`from_fields`, `into_alternative`/`from_alternative`), which `#[derive(Shape)]` states beside a type's shape. One trait for both would make those two impls overlap.

```rust
use alux_ext::ext;
use aluxcat_category::{Category, Compose};
use aluxcat_rep::Fields;

/// The identity on `A`, routed through its fields.
#[ext(name = ThroughFieldsExt)]
pub impl<This> This
where
    This: Category,
{
    fn through_fields<A, F>(&self) -> This::Hom<A, A>
    where
        This: Fields<A, F> + Compose<A, F, A>,
    {
        self.compose(self.abst_fields(), self.repr_fields())
    }
}
```

## Laws

| Suite | Law |
|---|---|
| `FieldsLaws` | `abst_fields ∘ repr_fields = id`, `repr_fields ∘ abst_fields = id` |
| `AlternativesLaws` | `abst_alternative ∘ repr_alternative = id`, `repr_alternative ∘ abst_alternative = id` |
