#![doc = include_str!("../README.md")]

mod array;
mod number;
mod rep;
mod term;
#[cfg(test)]
mod term_test;
mod traced;

pub use term::*;
