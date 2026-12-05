#![doc = include_str!("../README.md")]

mod cartesian;
mod category;
mod closed;
mod cocartesian;
mod constant;
mod denote;
mod distributive;
mod terminal;

#[cfg(feature = "laws")]
mod laws;

pub use aluxcat_macros::cat;
pub use cartesian::*;
pub use category::*;
pub use closed::*;
pub use cocartesian::*;
pub use constant::*;
pub use denote::*;
pub use distributive::*;
pub use terminal::*;

#[cfg(feature = "laws")]
pub use laws::*;
