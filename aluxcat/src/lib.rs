#![doc = include_str!("../README.md")]

/// `#[cat]`, naming every crate it uses through this one.
pub use aluxcat_macros::cat_via_facade as cat;

/// Extensions, which `#[cat]` states its terms as.
pub use alux_ext;

/// Categories with products, coproducts, exponentials, and constants: [`aluxcat_category`].
pub use aluxcat_category as category;

/// Truth values, comparison, arithmetic, and choice: [`aluxcat_num`].
pub use aluxcat_num as num;

/// Structs as their fields and enums as their alternatives: [`aluxcat_rep`].
pub use aluxcat_rep as rep;

/// The linear maps derivatives are made of: [`aluxcat_linear`].
pub use aluxcat_linear as linear;

/// Fixed-size arrays: [`aluxcat_array`].
pub use aluxcat_array as array;

/// Delay and feedback: [`aluxcat_traced`].
pub use aluxcat_traced as traced;

/// A morphism as a Rust function: [`aluxcat_fn`].
pub use aluxcat_fn as function;

/// A morphism as its own term: [`aluxcat_term`].
pub use aluxcat_term as term;

/// A morphism as a circuit: [`aluxcat_circuit`].
pub use aluxcat_circuit as circuit;

/// A morphism with its derivative: [`aluxcat_ad`].
pub use aluxcat_ad as ad;

/// A morphism in two categories at once: [`aluxcat_both`].
pub use aluxcat_both as both;
/// A morphism as the chain of primitives it composes: [`aluxcat_chain`].
pub use aluxcat_chain as chain;
/// A morphism as a function with parameters left to choose: [`aluxcat_choice`].
pub use aluxcat_choice as choice;
/// A morphism as the demand it makes on its input: [`aluxcat_demand`].
pub use aluxcat_demand as demand;
/// A morphism as a probabilistic function: [`aluxcat_distribution`].
pub use aluxcat_distribution as distribution;
/// A morphism as the widgets entering and showing its values: [`aluxcat_gui`].
pub use aluxcat_gui as gui;
/// A morphism as interval analysis: [`aluxcat_interval`].
pub use aluxcat_interval as interval;
/// A morphism with its inverse: [`aluxcat_iso`].
pub use aluxcat_iso as iso;
/// A morphism as a function chosen at each point: [`aluxcat_local`].
pub use aluxcat_local as local;
/// A linear map as its matrix: [`aluxcat_matrix`].
pub use aluxcat_matrix as matrix;
/// A morphism as a map of truncated power series: [`aluxcat_series`].
pub use aluxcat_series as series;
/// A morphism as a stack machine program: [`aluxcat_stack`].
pub use aluxcat_stack as stack;
/// A morphism between standard representations: [`aluxcat_standardize`].
pub use aluxcat_standardize as standardize;

/// A morphism with exact change propagation: [`aluxcat_incremental`].
pub use aluxcat_incremental as incremental;

/// A morphism as a Mealy machine: [`aluxcat_mealy`].
pub use aluxcat_mealy as mealy;

/// A circuit written as a GLSL function: [`aluxcat_glsl`].
pub use aluxcat_glsl as glsl;

/// A circuit written as SMT-LIB definitions: [`aluxcat_smt`].
pub use aluxcat_smt as smt;

/// A circuit written as a SystemVerilog module: [`aluxcat_verilog`].
pub use aluxcat_verilog as verilog;
