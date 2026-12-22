//! How a copy came to the page: by Paste, by Duplicate, or by a move or copy to another page.

/// How a copy came to the page: by Paste, by Duplicate, or by a move or copy to another page. A paste joins a classifier list by its box alone, a duplicate by the band below it too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasteRoute {
    Paste,
    Duplicate,
    /// A move or copy to another page of the drawing (`shape.transfer_page`, `transfer.rs`): the shapes keep their places on paper rather than being arranged inside the page's lists, and a
    /// move takes the shapes' comments along (`move_comments`).
    Transfer {
        move_comments: bool,
    },
}

impl PasteRoute {
    /// Whether the copies come by a transfer to another page.
    pub(super) fn transfers(self) -> bool {
        matches!(self, PasteRoute::Transfer { .. })
    }
}
