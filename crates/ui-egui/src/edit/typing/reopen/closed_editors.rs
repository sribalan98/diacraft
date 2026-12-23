//! The editors that steps of the history closed, oldest first.

use std::collections::VecDeque;

use super::Editor;
use super::mark::Mark;

/// The most closed editors kept: a step further back opens none.
const MOST_KEPT: usize = 16;

/// The editors that steps of the history closed, oldest first.
#[derive(Default)]
pub(in crate::edit) struct ClosedEditors(VecDeque<(Mark, Editor)>);

impl ClosedEditors {
    pub(super) fn keep(&mut self, mark: Mark, editor: Editor) {
        if self.0.len() >= MOST_KEPT {
            self.0.pop_front();
        }
        self.0.push_back((mark, editor));
    }

    /// The editor closed by the step that left the drawing as `now` says.
    pub(super) fn closed_by(&self, now: &Mark) -> Option<&Editor> {
        self.0.iter().rev().find(|(mark, _)| mark.is(now)).map(|(_, editor)| editor)
    }
}
