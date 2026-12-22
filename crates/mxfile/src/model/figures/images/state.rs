//! What the pictures of a read keep from one cell and one page to the next.

use std::collections::HashMap;
use std::collections::hash_map::RandomState;

use super::{Back, Got};

/// What the pictures of a read keep from one cell and one page to the next.
#[derive(Default)]
pub(in crate::model) struct State {
    /// The outcomes of the addresses of this page, by where their text is: the same cell style, or the same `def`, is found without a walk of the text.
    pub(super) here: HashMap<(usize, usize), Got>,
    /// The outcomes of every address of the file, by a hash of the text with two keys of its own, and its length.
    pub(super) all: HashMap<(usize, u64, u64), Got>,
    pub(super) keys: Option<(RandomState, RandomState)>,
    /// The bytes of the pictures held.
    pub(super) media_bytes: u64,
    /// The pictures held, for the names of their parts.
    pub(super) held: u32,
    /// The last shape `ID` given on this page.
    pub(super) ids: u32,
    pub(super) backs: Vec<Back>,
    /// The id the drawing has for the page of the file's id: the first page of an id keeps it.
    pub(super) pages: HashMap<String, u32>,
}

impl State {
    /// Begins a page whose shapes have the ids up to `ids`.
    pub(in crate::model) fn start_page(&mut self, ids: u32) {
        self.here.clear();
        self.ids = ids;
    }

    pub(super) fn next_id(&mut self) -> u32 {
        self.ids = self.ids.saturating_add(1);
        self.ids
    }
}
