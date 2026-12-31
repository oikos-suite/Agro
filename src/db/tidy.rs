//! What "Tidy up" keeps between two checks: what each file held when it was last read, and the list
//! of problems. See [`crate::edit`]'s `tidy` module for what is done with it.

mod files;
mod findings;

pub use findings::TidyScan;
