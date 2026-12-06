//! A line and its squared error as `#[cat]` functions, the descent that fits it, and the witness that
//! one loss value cannot say which way to move.

mod fit;
mod model;
mod witness;

pub use fit::*;
pub use model::*;
pub use witness::*;
