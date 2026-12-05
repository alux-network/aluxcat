#![doc = include_str!("../README.md")]

mod ad;
#[cfg(test)]
mod ad_law_test;
mod array;
mod closed;
mod descent;
mod dual;
mod number;
mod rep;
mod sum;

pub use ad::*;
pub use closed::Applied;
pub use descent::*;
pub use dual::*;
