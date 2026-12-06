//! A two-layer network as `#[cat]` functions over arrays, its training by reverse-mode gradients, and
//! the probes that recover a gradient from loss values alone, read by averaging and by least squares, and the
//! training trajectories that compose observation, decoding, an optimizer and the parameter update.

mod control;
mod data;
mod estimate;
mod evaluate;
mod net;
mod optimize;
mod probe;
mod train;
mod trajectory;

pub use control::*;
pub use data::*;
pub use estimate::*;
pub use evaluate::*;
pub use net::*;
pub use optimize::*;
pub use probe::*;
pub use train::*;
pub use trajectory::*;
