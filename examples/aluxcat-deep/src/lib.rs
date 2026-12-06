//! A two-layer network as `#[cat]` functions over arrays, its training by reverse-mode gradients, and
//! the probes that recover a gradient from loss values alone.

mod data;
mod net;
mod probe;
mod train;

pub use data::*;
pub use net::*;
pub use probe::*;
pub use train::*;
