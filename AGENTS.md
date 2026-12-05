# AluxCat repository guide

This file is the compact engineering authority for humans and coding agents working on AluxCat. Apply it to the whole repository.

## Product

AluxCat is Conal Elliott's compiling to categories in Rust. An ordinary Rust function marked `#[cat]` is converted to a morphism over small category algebras, and each interpreter of those algebras gives the one source another meaning: a function, a term, a circuit, a derivative, bounds, an incremental update, a state machine, or code for another target.

This repository owns the category algebras, the conversion, and their interpreters. Do not turn a specification into a framework, or let an interpreter's representation leak into a specification.

## Workspace

The members are listed in `Cargo.toml`, and [`README.md`](README.md) says what each crate is for.

```text
example -> aluxcat -> interpretation -> specification -> alux-ext
                         specification -> aluxcat-macros (re-exported as `cat`)
```

Specifications sit at the top level (`aluxcat-category`, `aluxcat-num`, `aluxcat-rep`, `aluxcat-linear`, `aluxcat-array`, `aluxcat-traced`). Interpreters live under `crates/`, the conversion under `macros/`, and examples under `examples/`. `aluxcat` is the facade a program depends on. A specification crate never names an interpreter.

## Authority

Read authority in this order:

1. The meaning a specification documents for an algebra defines the intended semantics.
2. Public trait signatures define primitive morphisms.
3. `#[ext]` bounds and bodies define derived terms.
4. Laws under the `laws` feature define reusable obligations.
5. `FnCat` through `Denote` is the reference meaning; every other interpreter witnesses it.
6. `#[cat]` expansion implements `convert`; it does not redefine a function's meaning.
7. Prose summarizes the artifacts above.

If these disagree, state the mismatch and fix the smallest authoritative layer that is wrong.

## Read order

1. `README.md`
2. `DENOTATIONAL_DESIGN.md`
3. `ARCHITECTURE.md`
4. `aluxcat-category/src`
5. the specification the work touches
6. the relevant interpreter under `crates/`
7. `macros/aluxcat-macros` only after the target term is clear
8. tests that compare interpretations

## Commands

```sh
just fmt
just build
just clippy
just doc
just test
just package
```

`just ci` runs all six in that order. Run the narrowest relevant test during development and `just ci` before finishing.

## Design by Meaning

- Ask what a morphism denotes before choosing a representation.
- A primitive is a capability trait taking the objects it relates as trait parameters: `Compose<A, B, C>`, `Fork<A, C, D>`.
- A carrier owns its morphisms and object constructors as associated types: `Hom`, `Prod`, `Coprod`, `Exp`.
- Derived terms are `#[ext]` methods over `This` with an explicit `where` clause; the clause is the term's interface.
- Trait definitions carry no bounds. An interpreter states the objects it admits by the bounds on its impls.
- Add a primitive only when no term over existing ones has the meaning.
- Keep interpreters thin: they choose a representation, never the meaning.

## Rust conventions

- Inherit edition, minimum Rust version, license, and common metadata from the workspace manifest.
- Declare dependencies in root `[workspace.dependencies]`; members use `dependency.workspace = true`.
- Require a workspace crate at its full version, patch included.
- Import `#[cat]` from `aluxcat_category` (or `aluxcat`), never from `aluxcat_macros`.
- Use `alux_ext::ext` for derived terms. Import generated extension traits and call methods directly.
- Root modules define the product surface: `lib.rs` is docs, `mod`, and `pub use` only.
- Order declarations and imports by visibility: `pub`, `pub(crate)`, then private. Keep imports at module scope and same-visibility imports contiguous.
- Keep a feature-gated declaration out of the main lists: `#[cfg(feature = "laws")] mod laws;` in its own group after the `mod` list, and its `pub use laws::*;` in its own group after the `pub use` list.
- Unsafe code is forbidden by workspace lint policy.
- Public items require concise documentation describing meaning. Use US English.
- A specification crate's `README.md` is its crate documentation through `#![doc = include_str!("../README.md")]`.

## Tests and laws

- A law is an equation between morphisms read through an observation: `Denote` for functions, `RunSeq` for streams.
- A law that holds only for some inputs states its precondition as a morphism: `guarded(pre, agree(lhs, rhs))`.
- Write a law as a method returning `anyhow::Result<()>` that fails with `ensure!` or `bail!`.
- Interpreters that are not functions state their adequacy in their tests: bounds hold every value, updates equal recomputation, derivatives match calculus.
- Circuits and terms pin what they draw and print; gold files live in `macros/aluxcat-macros/tests/gold`, rewritten with `UPDATE_GOLD=1`.
- Treat finite tests as executable evidence, not universal proof.

## Change workflow

1. State the semantic change in one sentence.
2. Identify the smallest primitive or term it needs.
3. Change the specification before any interpreter or the conversion.
4. Interpret it in `FnCat`, then in the other interpreters.
5. Add laws and agreement tests.
6. Update READMEs and `ARCHITECTURE.md` when the public concept changes.
7. Run `just ci`.

Use Conventional Commits 1.0.0: `<type>(<scope>): <imperative summary>`.
