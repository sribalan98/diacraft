//! What the window keeps of the Refresh Conflicts pane and of Select Matching Row.

use super::{Listed, Matching};

#[derive(Default)]
pub(crate) struct ConflictsState {
    /// The window's generation and the drawing's revision the list was read at.
    pub(super) read_at: Option<(u64, u64)>,
    pub(super) listed: Vec<Listed>,
    /// How many shapes in conflict the last answer left out.
    pub(super) left_out: usize,
    /// How many shapes were in conflict in all.
    pub(super) conflict_count: usize,
    /// The line under the introduction when the last answer left some conflicts out.
    pub(super) line: Option<String>,
    pub(super) selected: Option<(u32, u32, u32)>,
    pub(super) matching: Option<Matching>,
    /// What the engine refused the last press with.
    pub(super) said: Option<String>,
}

impl ConflictsState {
    /// Whether Select Matching Row is on the screen.
    pub(crate) fn is_open(&self) -> bool {
        self.matching.is_some()
    }
}
