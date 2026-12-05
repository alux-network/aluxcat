# Contributing to AluxCat

Read [`AGENTS.md`](AGENTS.md) before changing code. It defines the repository's authority order, Design by Meaning rules, Rust conventions, and required checks. Read [`DENOTATIONAL_DESIGN.md`](DENOTATIONAL_DESIGN.md) for the methodology and [`ARCHITECTURE.md`](ARCHITECTURE.md) for the workspace structure.

## Development

Install Rust 1.97, `just`, and `cargo-nextest`, then run:

```sh
just build
just test
just clippy
just doc
```

`just ci` runs the whole gate, and the [`justfile`](justfile) holds the full command every recipe stands for.

Dependencies belong in the root workspace manifest. Member crates inherit them with `dependency.workspace = true`.

## Pull requests

A semantic change should include:

- the meaning being added or changed
- the smallest primitive or derived term required by that meaning
- its interpretation in `FnCat` and in each interpreter that admits it
- a law or an agreement test against `FnCat`
- documentation updates when terminology, public API, or architecture changes

A change to `#[cat]` must include a conversion test and, when it changes what a function draws or prints, an updated gold file.

Before submitting, run `just ci`. Use Conventional Commits 1.0.0 for commit messages.
