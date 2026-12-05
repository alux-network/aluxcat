# AluxCat architecture

## Semantic shape

```text
#[cat] Rust function
    -> convert: a term over the category algebras
    -> derived terms as #[ext] methods
    -> one morphism, read by each interpreter
    -> laws and agreement with FnCat
```

## Layers

| Layer | Where | Owns |
| --- | --- | --- |
| Specifications | `aluxcat-*` at the top level | capability traits, derived terms, laws |
| Conversion | `macros/aluxcat-macros` | `#[cat]`, re-exported by `aluxcat-category` |
| Interpreters | `crates/aluxcat-*` | one representation of morphisms each |
| Targets | `crates/aluxcat-glsl`, `-smt`, `-verilog` | circuits written for another tool |
| Facade | `aluxcat` | every crate as a module, and a `#[cat]` that names them through it |
| Examples | `examples/aluxcat-*` | programs written once and read by several interpreters |

A specification depends on `alux-ext` and on the specifications it is stated over. An interpreter depends on the specifications it interprets, and on another interpreter only when it is built over one: `Ad<C>` over any `C`, `BothCat` over a matrix and a circuit, the targets over `CircuitCat`.

## Objects are trait parameters

concat constrains each method by the objects a category admits (`Ok k a`). Here a trait definition carries no bounds, so each primitive takes the objects it relates as trait parameters instead, `Compose<A, B, C>`, `Fork<A, C, D>`, and an interpreter states which objects it admits by the bounds on its impls of them. A carrier owns its morphisms and object constructors as associated types: `Category::Hom<A, B>`, `Cartesian::Prod<A, B>`, `Cocartesian::Coprod<A, B>`, `Closed::Exp<A, B>`.

A term's `where` clause is then exactly the interface it needs, operation by operation. Inside a `where` clause an object constructor is written fully qualified, `<This as Cartesian>::Prod<A, B>`, since `This::Prod` there is a cycle to rustc.

## Converting functions

`#[cat]` runs Conal Elliott's `convert` at macro expansion: the parameters form the environment, a variable is the projections that reach it, `let` extends the environment, an operator is its primitive after the fork of its operands, a local closure is inlined where it is applied, and a `match` is a join after `distl`. Alongside the morphism it states the function's `Ok` trait, the operations its term uses as one capability, so another `#[cat]` function can call it by requiring that trait alone. The details are in [`aluxcat-macros`](macros/aluxcat-macros).

## Laws

A law is an equation between morphisms, read through an observation the interpreter supplies: `Denote` for functions, `RunSeq` for stream functions. Interpreters that are not functions state their own adequacy in their tests: intervals hold every value the function answers, incremental updates equal recomputation, derivatives match calculus, circuits and terms pin what they draw and print. A law that holds only for some inputs states its precondition as a morphism, `guarded(pre, agree(lhs, rhs))`, so every interpreter reads it.
