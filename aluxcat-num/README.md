# aluxcat-num

`aluxcat-num` states truth values, comparison, arithmetic, and choice as morphisms of an [`aluxcat-category`](../aluxcat-category) category. A program that adds or compares is a term over these algebras, so it can be run, written down, or differentiated.

```rust
use alux_ext::ext;
use aluxcat_category::{Cartesian, Compose, Exl, Exr, Fork};
use aluxcat_num::Num;

/// `x * x + y`, stated once, as a morphism of whichever category it is handed.
#[ext(name = SquarePlusExt)]
pub impl<This> This
where
    This: Cartesian,
{
    fn square_plus<A>(&self) -> This::Hom<This::Prod<A, A>, A>
    where
        This: Num<A> + Exl<A, A> + Exr<A, A>,
        This: Fork<<This as Cartesian>::Prod<A, A>, <This as Cartesian>::Prod<A, A>, A>,
        This: Fork<<This as Cartesian>::Prod<A, A>, A, A>,
        This: Compose<<This as Cartesian>::Prod<A, A>, <This as Cartesian>::Prod<A, A>, A>,
        This: Compose<<This as Cartesian>::Prod<A, A>, <This as Cartesian>::Prod<<This as Cartesian>::Prod<A, A>, A>, <This as Cartesian>::Prod<A, A>>,
        This: Compose<<This as Cartesian>::Prod<<This as Cartesian>::Prod<A, A>, A>, <This as Cartesian>::Prod<A, A>, A>,
    {
        let xx = self.compose(self.mul(), self.fork(self.exl(), self.exl()));
        let pair = self.fork(xx, self.exr());
        self.compose(self.add(), pair)
    }
}
```

Writing these `where` clauses by hand is what `#[cat]` exists to spare: it converts `|(x, y)| x * x + y` to the same term and states the clause itself.

## Vocabulary

| concat class | Trait | Primitives | Derived (`#[ext]`) |
|---|---|---|---|
| `BoolCat` | `Boolean` (owns `Bool`), `Logic` | `not`, `and`, `or`, `xor` | `implies` |
| | `Truth` | `truth`: Rust's `bool` as the carrier's, for literals | |
| `IfCat` | `Conditional<A>` | `if_then_else` of `(c, (a, b))` | |
| `EqCat` | `Equality<A>` | `equal`, `not_equal` | |
| `OrdCat` | `Order<A>` | `less_than`, `greater_than`, `less_or_equal`, `greater_or_equal` | `minimum`, `maximum`, `choose_by` (by `if`) |
| `MinMaxCat` | `MinMax<A>` | `min`, `max` | |
| `NumCat` | `Num<A>` | `negate`, `add`, `sub`, `mul` | `square`, `zero` (`sub ∘ dup`) |
| `FractionalCat` | `Fractional<A>` | `recip`, `divide` | |
| `FloatingCat` | `Floating<A>` | `exp`, `log`, `sqrt`, `sin`, `cos` | |
| `IntegralCat` | `Integral<A>` | `quot`, `rem`, truncating as Rust's `/` and `%` on integers | |
| `RealFracCat` | `RealFrac<A>` | `floor`, `ceiling`, `truncate` | |
| `FromIntegralCat` | `Convert<A, B>` | `convert`, Rust's `as` between numbers | |

## Laws as terms

A law's equation is a morphism, so every interpreter reads it, and a law that holds only for some inputs states its precondition as one too:

| Term (`ImplicationExt`) | Morphism |
|---|---|
| `implies` | `p ⇒ q`: `or ∘ (not × id)`, over `Implication` |
| `agree(lhs, rhs)` | the equation `lhs = rhs`: `equal ∘ (lhs △ rhs)` |
| `guarded(pre, law)` | `pre ⇒ law`, pointwise: `implies ∘ (pre △ law)` |

`Implication` names what `implies` and `guarded` need of a category in one capability: `Logic`, and `id`, the projections, `fork`, and composition at `Bool` and `Bool × Bool`. It has a blanket impl, so any category stating those states it.

The precondition is part of the law's term, so it cannot be skipped: the function interpreter evaluates it, the term interpreter prints it, and a solver could prove it.

## Laws

| Suite | Law |
|---|---|
| `LogicLaws` | `not ∘ not = id`, De Morgan, `xor` is `or` without `and` |
| `ConditionalLaws` | `if` answers one of its alternatives; negating the condition swaps them |
| `EqualityLaws` | `equal` tells exactly the equal pairs, symmetrically; `not_equal = not ∘ equal` |
| `OrderLaws` | `< = not ∘ >=`, `> = < ∘ swap`, `<= = >= ∘ swap`, `<= = < or ==` |
| `NumLaws` | `negate ∘ negate = id`, `add ∘ (id △ zero) = id`, `+` and `*` commute, `- = + ∘ second negate` |
| `MinMaxLaws` | `min` and `max` answer the pair, in order |
| `ImpliesLaws` | `implies` is its truth table |
| `FractionalLaws` | `b ≠ 0 ⇒ divide = mul ∘ second recip`, as `guarded(not_equal ∘ (exr △ zero ∘ exr), agree(…))` |
| `FloatingLaws` | `0 < a ≤ b ⇒ f a ≤ f b` for `exp`, `log`, `sqrt`; `0 ≤ exp a`; `0 ≤ a ⇒ 0 ≤ sqrt a`; `sin ∘ negate = negate ∘ sin`; `cos ∘ negate = cos` |
| `FloatingInverseLaws` | `0 < a ⇒ exp ∘ log ≈ id`; `\|a\| ≤ 700 ⇒ log ∘ exp ≈ id`; `0 ≤ a ⇒ sqrt a² ≈ a`; `sin² + cos² ≈ 1` |

The arithmetic laws are exact equations. A floating-point interpreter obeys `FractionalLaws` on inputs where rounding cannot tell the two sides apart, such as powers of two.

A guarded law also answers alux-laws' `Given::Vacuous` where its precondition, read through `Denote`, is false. A check then reports how many inputs tested the equation itself: `FractionalLaws` over divisors that include zero counts the zero ones as vacuous, not as held.

`FloatingLaws` states what the elementary functions keep exactly, rounding included: order, sign, and symmetry. `FloatingInverseLaws` states their inverse equations up to rounding, through `near(lhs, rhs)`, the morphism `|lhs − rhs| ≤ TOLERANCE · (1 + |rhs|)`. The approximation is part of the law's term, as a precondition is, so every interpreter reads it.
