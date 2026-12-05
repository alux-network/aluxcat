# aluxcat-category

`aluxcat-category` states categories as capability algebras: the vocabulary a compiling-to-categories program is interpreted in.

The crate is a specification. It carries no interpreter. A program is a term over these algebras, and an interpreter gives it reality: Rust functions, its own syntax, a circuit, a derivative. None of those is *the* meaning of the program. Each is what the term means to that interpreter.

```rust
use alux_ext::ext;
use aluxcat_category::{Cartesian, CartesianExt as _, Compose, Exl, Exr, Fork};

/// Swapping twice, stated once, folded by whichever category it is handed.
#[ext(name = SwapTwiceExt)]
pub impl<This> This
where
    This: Cartesian,
{
    fn swap_twice<A, B>(&self) -> This::Hom<This::Prod<A, B>, This::Prod<A, B>>
    where
        This: Exl<A, B> + Exr<A, B> + Exl<B, A> + Exr<B, A>,
        This: Fork<<This as Cartesian>::Prod<A, B>, B, A> + Fork<<This as Cartesian>::Prod<B, A>, A, B>,
        This: Compose<<This as Cartesian>::Prod<A, B>, <This as Cartesian>::Prod<B, A>, <This as Cartesian>::Prod<A, B>>,
    {
        self.compose(self.swap::<B, A>(), self.swap::<A, B>())
    }
}
```

## Objects are admitted where an interpreter implements an operation

A carrier owns its morphisms (`Category::Hom`) and its object constructors (`Cartesian::Prod`, `Cocartesian::Coprod`, `Closed::Exp`, `Terminal::Unit`). Each operation takes the objects it relates as trait parameters: `Compose<A, B, C>`, `Fork<A, C, D>`, `Curry<A, B, C>`. An interpreter states which objects it admits by the bounds on its impls of those operations. That is where concat's `Ok k a` constraints live.

Inside a `where` clause an object constructor is written fully qualified, `<This as Cartesian>::Prod<A, B>`: the shorthand `This::Prod` names `This`'s bounds while they are being computed, which rustc reports as a cycle.

A term states the operations it uses at the objects it uses them, so its `where` clause is the exact interface it needs. `#[cat]` in `aluxcat-macros` writes that clause for a converted function, as concat's plugin solves `Ok` constraints for it.

## Vocabulary

| concat class | Object | Primitives | Derived (`#[ext]`) |
|---|---|---|---|
| `Category` | `Hom<A, B>` | `Identity::id`, `Compose::compose` | `then` |
| `ProductCat` | `Prod<A, B>` | `Exl::exl`, `Exr::exr`, `Fork::fork` (`&&&`) | `cross` (`***`), `first`, `second`, `dup`, `swap` |
| `TerminalCat` | `Unit` | `It::it` | |
| `CoproductCat` | `Coprod<A, B>` | `Inl::inl`, `Inr::inr`, `Join::join` (`\|\|\|`) | `plus` (`+++`), `jam`, `swap_sum` |
| `DistribCat` | | `Distl::distl`, `Distr::distr` | |
| `ClosedCat` | `Exp<A, B>` | `Apply::apply`, `Curry::curry` | `uncurry` |
| `ConstCat` | | `Constant::constant` | |

`Denote<A, B>` is the meaning of a morphism as a function. It is what the laws are stated through.

## Laws

Under the `laws` feature every law is an equation between two morphisms, read as equality of the functions they denote.

| Suite | Law |
|---|---|
| `IdentityLaws` | `id ∘ f = f`, `f ∘ id = f` |
| `CompositionLaws` | `h ∘ (g ∘ f) = (h ∘ g) ∘ f` |
| `ForkLaws` | `exl ∘ (f △ g) = f`, `exr ∘ (f △ g) = g` |
| `ProductLaws` | `exl △ exr = id` |
| `TerminalLaws` | every `f : A → 1` is `it` |
| `JoinLaws` | `(f ▽ g) ∘ inl = f`, `(f ▽ g) ∘ inr = g` |
| `CoproductLaws` | `inl ▽ inr = id` |
| `ConstantLaws` | `const b` answers `b` |
| `ClosedLaws` | `uncurry (curry f) = f` |
| `DistributiveLaws` | `distl ∘ second inl = inl`, `distl ∘ second inr = inr` |
