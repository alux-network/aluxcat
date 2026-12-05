#![doc = include_str!("../README.md")]

mod array;
#[cfg(test)]
mod array_law_test;
mod function;
#[cfg(test)]
mod function_law_test;
mod linear;
#[cfg(test)]
mod linear_law_test;
mod number;
#[cfg(test)]
mod number_law_test;
mod rep;
#[cfg(test)]
mod rep_law_test;

pub use function::*;
pub use linear::Additive;
pub use rep::{Nest, NestSum};
