//! A list item being built: its marker's line, its pieces, and the items under it.

use super::{Parser, Piece};

/// A list item being built: its marker's line, its pieces, and the items under it.
pub(super) struct Build {
    pub(super) pieces: Vec<Piece>,
    pub(super) sub_ordered: Option<bool>,
    pub(super) subs: Vec<Build>,
}

impl Build {
    pub(super) fn new(line: usize, text: &str, parser: &mut Parser<'_>) -> Build {
        let first = parser.clean(line, text);
        Build { pieces: vec![(line, first)], sub_ordered: None, subs: Vec::new() }
    }
}
