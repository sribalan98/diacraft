//! What the arranging did beside placing the drawing.

/// What the arranging did beside placing the drawing.
#[derive(Debug, Default)]
pub(in crate::io::formats::bpmnfile) struct Arranged {
    /// Why a page was not laid out, or not fitted, in the words of the command that would not.
    pub(in crate::io::formats::bpmnfile) refused: Option<String>,
    /// The connectors that keep a straight first guess, past the most one open routes.
    pub(in crate::io::formats::bpmnfile) left_unrouted: u64,
}

impl Arranged {
    pub(in crate::io::formats::bpmnfile) fn add(&mut self, page: Arranged) {
        self.left_unrouted = self.left_unrouted.saturating_add(page.left_unrouted);
        self.refused = self.refused.take().or(page.refused);
    }
}
