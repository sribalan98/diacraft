//! What the walk of one `text` element gathers.

use super::{Ask, Found, Piece};
use crate::read::style::Style;

/// What the walk of one `text` element gathers.
#[derive(Default)]
pub(super) struct Gathered {
    pub(super) pieces: Vec<Piece>,
    pub(super) pending: Ask,
    /// The last letter was white space, so that more of it collapses.
    pub(super) after_space: bool,
    /// The runs of letters met, shown or not, so that a span can say whether it held any.
    pub(super) runs_met: u64,
}

impl Gathered {
    pub(super) fn push(&mut self, text: String, style: &Style) {
        if text.is_empty() {
            return;
        }
        if self.pieces.is_empty() || self.pending.moves() {
            self.pieces.push(Piece { ask: std::mem::take(&mut self.pending), runs: Vec::new() });
        }
        self.pending = Ask::default();
        if let Some(piece) = self.pieces.last_mut() {
            piece.runs.push(Found { text, style: style.clone() });
        }
    }
}
