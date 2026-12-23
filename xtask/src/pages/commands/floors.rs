//! The fewest commands a scan of the source accepts.

use crate::pages::help::engine_commands;

/// The fewest commands of each registry that the scan accepts. A lower count means the walk or the shape of a table changed, and every command it no longer reads
/// would leave the pages without a word.
#[derive(Debug, Clone, Copy)]
pub struct Floors {
    pub engine: usize,
    pub window: usize,
}

impl Floors {
    /// The floors of this repository, just under the real counts.
    pub const REPOSITORY: Floors = Floors { engine: engine_commands::FLOOR, window: 255 };
}
