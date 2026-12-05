#![doc = include_str!("../README.md")]

mod lifted;
mod mealy;
#[cfg(test)]
mod mealy_law_test;

pub use mealy::*;
