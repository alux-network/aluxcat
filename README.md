# AluxCat

[![Build and Test][ga-badge]][ga-url]
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

`aluxcat` is Conal Elliott's [compiling to categories](https://github.com/compiling-to-categories/concat) in Rust, designed by meaning. An ordinary Rust function marked `#[cat]` is converted to a morphism over small category algebras, and each interpreter of those algebras gives the one source another meaning: it runs, it is written down, it is drawn as a circuit, it is differentiated, it is bounded, it is updated incrementally, or it runs as a state machine.

```rust ignore
use aluxcat_category::cat;

#[cat]
fn magnitude(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

magnitude(3.0, 4.0);                                           // plain Rust: 5
FnCat.denote(&FnCat.magnitude(), (3.0, 4.0));                  // the morphism, run: 5
TermCat.magnitude().to_string();                               // its term
CircuitCat.magnitude().graph().dot();                          // its circuit, as Graphviz dot
Ad(Dual(FnCat)).magnitude().derivative((3.0, 4.0)).call(1.0);  // its gradient: (0.6, 0.8)
IntervalCat.magnitude().bounds(Iv::pair(…, …));                // its bounds over a box
```

## Crates

| Crate | | Responsibility |
| --- | --- | --- |
| [`aluxcat`](aluxcat)<br>[`aluxcat-macros`](macros/aluxcat-macros) | [![crates.io][v-aluxcat]][c-aluxcat] [![docs.rs][d-aluxcat]][r-aluxcat]<br>[![crates.io][v-macros]][c-macros] [![docs.rs][d-macros]][r-macros] | Every crate, as modules<br>The `#[cat]` conversion |

## Specifications

What a category algebra means, with no interpreter in it: capability traits, the terms derived over them as `#[ext]` methods, and laws under the `laws` feature. Each depends on `alux-ext` and on the specifications it is stated over, which are listed before it. `#[cat]` is re-exported from `aluxcat-category`; the procedural macro itself lives under [`macros/`](macros).

| Crate | | Responsibility |
| --- | --- | --- |
| [`aluxcat-category`](aluxcat-category) | [![crates.io][v-category]][c-category] [![docs.rs][d-category]][r-category] | Categories and their products<br>concat's `Category` |
| [`aluxcat-num`](aluxcat-num) | [![crates.io][v-num]][c-num] [![docs.rs][d-num]][r-num] | Truth, comparison, arithmetic, choice<br>concat's `NumCat` |
| [`aluxcat-rep`](aluxcat-rep) | [![crates.io][v-rep]][c-rep] [![docs.rs][d-rep]][r-rep] | Structs and enums as their parts<br>concat's `HasRep` |
| [`aluxcat-linear`](aluxcat-linear) | [![crates.io][v-linear]][c-linear] [![docs.rs][d-linear]][r-linear] | The linear maps of derivatives<br>concat's `Additive` |
| [`aluxcat-array`](aluxcat-array) | [![crates.io][v-array]][c-array] [![docs.rs][d-array]][r-array] | Fixed-size arrays<br>concat's indexed products |
| [`aluxcat-traced`](aluxcat-traced) | [![crates.io][v-traced]][c-traced] [![docs.rs][d-traced]][r-traced] | Delay and feedback<br>concat's `DelayCat`, `LoopCat` |

## Interpretations

These crates interpret the specifications above, each giving a converted function another meaning. Each lives under [`crates/`](crates), so the specifications can be used without any particular interpreter.

### Of a morphism

| Crate | | Interprets a morphism as |
| --- | --- | --- |
| [`aluxcat-fn`](crates/aluxcat-fn) | [![crates.io][v-fn]][c-fn] [![docs.rs][d-fn]][r-fn] | a Rust function<br>concat's `(->)` |
| [`aluxcat-term`](crates/aluxcat-term) | [![crates.io][v-term]][c-term] [![docs.rs][d-term]][r-term] | its own term<br>concat's `Syntactic` |
| [`aluxcat-circuit`](crates/aluxcat-circuit) | [![crates.io][v-circuit]][c-circuit] [![docs.rs][d-circuit]][r-circuit] | a circuit graph<br>concat's `Circuit` |
| [`aluxcat-ad`](crates/aluxcat-ad) | [![crates.io][v-ad]][c-ad] [![docs.rs][d-ad]][r-ad] | a function and its derivative<br>concat's `GAD` |
| [`aluxcat-interval`](crates/aluxcat-interval) | [![crates.io][v-interval]][c-interval] [![docs.rs][d-interval]][r-interval] | output bounds for input bounds<br>concat's `Interval` |
| [`aluxcat-matrix`](crates/aluxcat-matrix) | [![crates.io][v-matrix]][c-matrix] [![docs.rs][d-matrix]][r-matrix] | a matrix<br>concat's `L` |
| [`aluxcat-stack`](crates/aluxcat-stack) | [![crates.io][v-stack]][c-stack] [![docs.rs][d-stack]][r-stack] | a stack machine program<br>concat's `StackVM` |
| [`aluxcat-both`](crates/aluxcat-both) | [![crates.io][v-both]][c-both] [![docs.rs][d-both]][r-both] | a matrix and a circuit at once<br>concat's `LC` |
| [`aluxcat-chain`](crates/aluxcat-chain) | [![crates.io][v-chain]][c-chain] [![docs.rs][d-chain]][r-chain] | its sequence of primitives<br>concat's `Chain` |
| [`aluxcat-choice`](crates/aluxcat-choice) | [![crates.io][v-choice]][c-choice] [![docs.rs][d-choice]][r-choice] | a function with fitted parameters<br>concat's `Choice` |
| [`aluxcat-gui`](crates/aluxcat-gui) | [![crates.io][v-gui]][c-gui] [![docs.rs][d-gui]][r-gui] | input and output widgets<br>concat's `Gui` |
| [`aluxcat-iso`](crates/aluxcat-iso) | [![crates.io][v-iso]][c-iso] [![docs.rs][d-iso]][r-iso] | a morphism and its inverse<br>concat's `Isomorphism` |
| [`aluxcat-demand`](crates/aluxcat-demand) | [![crates.io][v-demand]][c-demand] [![docs.rs][d-demand]][r-demand] | input demand from output demand<br>concat's `Demand` |
| [`aluxcat-local`](crates/aluxcat-local) | [![crates.io][v-local]][c-local] [![docs.rs][d-local]][r-local] | a function chosen per point<br>concat's `Local` |
| [`aluxcat-series`](crates/aluxcat-series) | [![crates.io][v-series]][c-series] [![docs.rs][d-series]][r-series] | Taylor coefficients<br>concat's `Polynomial` |
| [`aluxcat-standardize`](crates/aluxcat-standardize) | [![crates.io][v-standardize]][c-standardize] [![docs.rs][d-standardize]][r-standardize] | a function on standard forms<br>concat's `Standardize` |
| [`aluxcat-distribution`](crates/aluxcat-distribution) | [![crates.io][v-distribution]][c-distribution] [![docs.rs][d-distribution]][r-distribution] | a finite distribution<br>concat's `Distribution` |
| [`aluxcat-incremental`](crates/aluxcat-incremental) | [![crates.io][v-incremental]][c-incremental] [![docs.rs][d-incremental]][r-incremental] | a value and its exact change<br>concat's `Incremental` |
| [`aluxcat-mealy`](crates/aluxcat-mealy) | [![crates.io][v-mealy]][c-mealy] [![docs.rs][d-mealy]][r-mealy] | a state machine<br>concat's `Mealy` |

### Of a circuit

| Crate | | Writes a circuit as |
| --- | --- | --- |
| [`aluxcat-glsl`](crates/aluxcat-glsl) | [![crates.io][v-glsl]][c-glsl] [![docs.rs][d-glsl]][r-glsl] | a GLSL function<br>concat's `GLSL` |
| [`aluxcat-smt`](crates/aluxcat-smt) | [![crates.io][v-smt]][c-smt] [![docs.rs][d-smt]][r-smt] | SMT-LIB definitions<br>concat's `SMT` |
| [`aluxcat-verilog`](crates/aluxcat-verilog) | [![crates.io][v-verilog]][c-verilog] [![docs.rs][d-verilog]][r-verilog] | a SystemVerilog module<br>concat's `Verilog` |

## Examples

| Crate | Shows |
| --- | --- |
| [`aluxcat-regression`](examples/aluxcat-regression) | A line fitted by gradient descent |
| [`aluxcat-fft`](examples/aluxcat-fft) | An 8-point FFT and its netlist |
| [`aluxcat-scan`](examples/aluxcat-scan) | Serial and parallel prefix sums |
| [`aluxcat-deep`](examples/aluxcat-deep) | A small network, trained |
| [`aluxcat-tree`](examples/aluxcat-tree) | Scans of perfect binary trees |
| [`aluxcat-image`](examples/aluxcat-image) | Functional images as text and GLSL |

## Semantic shape

```text
#[cat] Rust function -> morphism over category algebras -> each interpreter's meaning
```

A specification states what a morphism means; an interpreter chooses how to represent it. `FnCat` is the reference meaning, and every other interpreter agrees with it wherever it is defined.

## Documentation

- [`DENOTATIONAL_DESIGN.md`](DENOTATIONAL_DESIGN.md) defines the meaning-first methodology and review rules.
- [`ARCHITECTURE.md`](ARCHITECTURE.md) maps those rules to the category algebras, the conversion, and the interpreters.
- [`AGENTS.md`](AGENTS.md) is the compact engineering authority and CI checklist.
- [`CONTRIBUTING.md`](CONTRIBUTING.md) describes contribution expectations.

## Development

```sh
just ci
```

That runs, in order, `just fmt`, `just build`, `just clippy`, `just doc`, `just test`, and `just package`. Each is also runnable on its own during development. The [`justfile`](justfile) holds the full command every recipe stands for.

## Publication

Packages are licensed under MIT. `just release <crate>:<level>...` bumps, publishes in dependency order, tags, and pushes them in one `chore: release` commit; without `--execute` it is a dry run.

## TODO

concat's remaining classes:

- [ ] `EnumCat` (succ, pred), `BottomCat`, `UnknownCat`
- [ ] Monoidal and braided structure as classes: `MonoidalPCat`, `BraidedPCat`, `AssociativePCat`, and the coproduct forms (ours are derived terms)
- [ ] Indexed coproducts: `IxCoproductCat`, `IxMonoidalSCat`
- [ ] `TraversableCat`, `RepresentableCat`, `MinMaxFunctorCat`, `AddCat`, `ScalarCat`, and `ArrayCat` over containers other than fixed arrays
- [ ] `TracedCat` as a general trace, `CoterminalCat`, `FiniteCat`, `AbelianCat`, `FlipCat`

Data and examples:

- [ ] FFTs over trees (`RBin`, `LVec`); ours is over arrays
- [ ] Left-vector trees (`LVec`), and `TArr` and `Finite` as index types
- [ ] `Deep`'s three-layer `lr3`; ours stops at `lr2`

Plugin:

- [ ] The gold cases of `BasicTests` over derivatives (`runSynCircDers`) and over functions as containers (`sum @((->) Bool)`, `fmap` over functions)

Tools:

- [ ] Run `satisfy`, GLSL, SMT, and Verilog output against real tools (z3, glslang, Verilator)


[v-aluxcat]: https://img.shields.io/crates/v/aluxcat
[c-aluxcat]: https://crates.io/crates/aluxcat
[d-aluxcat]: https://docs.rs/aluxcat/badge.svg
[r-aluxcat]: https://docs.rs/aluxcat
[v-macros]: https://img.shields.io/crates/v/aluxcat-macros
[c-macros]: https://crates.io/crates/aluxcat-macros
[d-macros]: https://docs.rs/aluxcat-macros/badge.svg
[r-macros]: https://docs.rs/aluxcat-macros
[v-category]: https://img.shields.io/crates/v/aluxcat-category
[c-category]: https://crates.io/crates/aluxcat-category
[d-category]: https://docs.rs/aluxcat-category/badge.svg
[r-category]: https://docs.rs/aluxcat-category
[v-num]: https://img.shields.io/crates/v/aluxcat-num
[c-num]: https://crates.io/crates/aluxcat-num
[d-num]: https://docs.rs/aluxcat-num/badge.svg
[r-num]: https://docs.rs/aluxcat-num
[v-rep]: https://img.shields.io/crates/v/aluxcat-rep
[c-rep]: https://crates.io/crates/aluxcat-rep
[d-rep]: https://docs.rs/aluxcat-rep/badge.svg
[r-rep]: https://docs.rs/aluxcat-rep
[v-linear]: https://img.shields.io/crates/v/aluxcat-linear
[c-linear]: https://crates.io/crates/aluxcat-linear
[d-linear]: https://docs.rs/aluxcat-linear/badge.svg
[r-linear]: https://docs.rs/aluxcat-linear
[v-array]: https://img.shields.io/crates/v/aluxcat-array
[c-array]: https://crates.io/crates/aluxcat-array
[d-array]: https://docs.rs/aluxcat-array/badge.svg
[r-array]: https://docs.rs/aluxcat-array
[v-traced]: https://img.shields.io/crates/v/aluxcat-traced
[c-traced]: https://crates.io/crates/aluxcat-traced
[d-traced]: https://docs.rs/aluxcat-traced/badge.svg
[r-traced]: https://docs.rs/aluxcat-traced
[v-fn]: https://img.shields.io/crates/v/aluxcat-fn
[c-fn]: https://crates.io/crates/aluxcat-fn
[d-fn]: https://docs.rs/aluxcat-fn/badge.svg
[r-fn]: https://docs.rs/aluxcat-fn
[v-term]: https://img.shields.io/crates/v/aluxcat-term
[c-term]: https://crates.io/crates/aluxcat-term
[d-term]: https://docs.rs/aluxcat-term/badge.svg
[r-term]: https://docs.rs/aluxcat-term
[v-circuit]: https://img.shields.io/crates/v/aluxcat-circuit
[c-circuit]: https://crates.io/crates/aluxcat-circuit
[d-circuit]: https://docs.rs/aluxcat-circuit/badge.svg
[r-circuit]: https://docs.rs/aluxcat-circuit
[v-ad]: https://img.shields.io/crates/v/aluxcat-ad
[c-ad]: https://crates.io/crates/aluxcat-ad
[d-ad]: https://docs.rs/aluxcat-ad/badge.svg
[r-ad]: https://docs.rs/aluxcat-ad
[v-interval]: https://img.shields.io/crates/v/aluxcat-interval
[c-interval]: https://crates.io/crates/aluxcat-interval
[d-interval]: https://docs.rs/aluxcat-interval/badge.svg
[r-interval]: https://docs.rs/aluxcat-interval
[v-matrix]: https://img.shields.io/crates/v/aluxcat-matrix
[c-matrix]: https://crates.io/crates/aluxcat-matrix
[d-matrix]: https://docs.rs/aluxcat-matrix/badge.svg
[r-matrix]: https://docs.rs/aluxcat-matrix
[v-stack]: https://img.shields.io/crates/v/aluxcat-stack
[c-stack]: https://crates.io/crates/aluxcat-stack
[d-stack]: https://docs.rs/aluxcat-stack/badge.svg
[r-stack]: https://docs.rs/aluxcat-stack
[v-both]: https://img.shields.io/crates/v/aluxcat-both
[c-both]: https://crates.io/crates/aluxcat-both
[d-both]: https://docs.rs/aluxcat-both/badge.svg
[r-both]: https://docs.rs/aluxcat-both
[v-chain]: https://img.shields.io/crates/v/aluxcat-chain
[c-chain]: https://crates.io/crates/aluxcat-chain
[d-chain]: https://docs.rs/aluxcat-chain/badge.svg
[r-chain]: https://docs.rs/aluxcat-chain
[v-choice]: https://img.shields.io/crates/v/aluxcat-choice
[c-choice]: https://crates.io/crates/aluxcat-choice
[d-choice]: https://docs.rs/aluxcat-choice/badge.svg
[r-choice]: https://docs.rs/aluxcat-choice
[v-gui]: https://img.shields.io/crates/v/aluxcat-gui
[c-gui]: https://crates.io/crates/aluxcat-gui
[d-gui]: https://docs.rs/aluxcat-gui/badge.svg
[r-gui]: https://docs.rs/aluxcat-gui
[v-iso]: https://img.shields.io/crates/v/aluxcat-iso
[c-iso]: https://crates.io/crates/aluxcat-iso
[d-iso]: https://docs.rs/aluxcat-iso/badge.svg
[r-iso]: https://docs.rs/aluxcat-iso
[v-demand]: https://img.shields.io/crates/v/aluxcat-demand
[c-demand]: https://crates.io/crates/aluxcat-demand
[d-demand]: https://docs.rs/aluxcat-demand/badge.svg
[r-demand]: https://docs.rs/aluxcat-demand
[v-local]: https://img.shields.io/crates/v/aluxcat-local
[c-local]: https://crates.io/crates/aluxcat-local
[d-local]: https://docs.rs/aluxcat-local/badge.svg
[r-local]: https://docs.rs/aluxcat-local
[v-series]: https://img.shields.io/crates/v/aluxcat-series
[c-series]: https://crates.io/crates/aluxcat-series
[d-series]: https://docs.rs/aluxcat-series/badge.svg
[r-series]: https://docs.rs/aluxcat-series
[v-standardize]: https://img.shields.io/crates/v/aluxcat-standardize
[c-standardize]: https://crates.io/crates/aluxcat-standardize
[d-standardize]: https://docs.rs/aluxcat-standardize/badge.svg
[r-standardize]: https://docs.rs/aluxcat-standardize
[v-distribution]: https://img.shields.io/crates/v/aluxcat-distribution
[c-distribution]: https://crates.io/crates/aluxcat-distribution
[d-distribution]: https://docs.rs/aluxcat-distribution/badge.svg
[r-distribution]: https://docs.rs/aluxcat-distribution
[v-incremental]: https://img.shields.io/crates/v/aluxcat-incremental
[c-incremental]: https://crates.io/crates/aluxcat-incremental
[d-incremental]: https://docs.rs/aluxcat-incremental/badge.svg
[r-incremental]: https://docs.rs/aluxcat-incremental
[v-mealy]: https://img.shields.io/crates/v/aluxcat-mealy
[c-mealy]: https://crates.io/crates/aluxcat-mealy
[d-mealy]: https://docs.rs/aluxcat-mealy/badge.svg
[r-mealy]: https://docs.rs/aluxcat-mealy
[v-glsl]: https://img.shields.io/crates/v/aluxcat-glsl
[c-glsl]: https://crates.io/crates/aluxcat-glsl
[d-glsl]: https://docs.rs/aluxcat-glsl/badge.svg
[r-glsl]: https://docs.rs/aluxcat-glsl
[v-smt]: https://img.shields.io/crates/v/aluxcat-smt
[c-smt]: https://crates.io/crates/aluxcat-smt
[d-smt]: https://docs.rs/aluxcat-smt/badge.svg
[r-smt]: https://docs.rs/aluxcat-smt
[v-verilog]: https://img.shields.io/crates/v/aluxcat-verilog
[c-verilog]: https://crates.io/crates/aluxcat-verilog
[d-verilog]: https://docs.rs/aluxcat-verilog/badge.svg
[r-verilog]: https://docs.rs/aluxcat-verilog

[ga-badge]: https://github.com/alux-network/aluxcat/actions/workflows/rust.yml/badge.svg?branch=master
[ga-url]: https://github.com/alux-network/aluxcat/actions?query=branch:master
