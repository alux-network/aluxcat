#![doc = include_str!("../README.md")]

mod array;

#[cfg(feature = "laws")]
mod laws;

pub use array::*;

#[cfg(feature = "laws")]
pub use laws::*;
