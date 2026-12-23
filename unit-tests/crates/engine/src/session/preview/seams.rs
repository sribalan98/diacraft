//! Preview seams that the tests call: the whole of a theme or command preview on a copy of the drawing.

use serde_json::Value;

use super::{CommandPreview, Prepared, Session};
use crate::error::Result;
use crate::theme::{self, PreviewRequest};

impl Session {
    /// A copy of the drawing with `request` applied to `page`, as `theme.apply` or `theme.variant` would apply it, and **nothing changed**: no command is run, so there is no undo step, no
    /// revision and no unsaved mark, and the redo stack stays. A page past the preview's budget is refused in words.
    pub fn preview_theme(&self, page: u32, request: &PreviewRequest) -> Result<theme::Preview> {
        self.prepare_theme_preview(page, request)?.run()
    }

    /// The drawing that `id` with `params` would make of `page`, worked out on a copy, or why there is none: an error where a press would refuse,
    /// and [`CommandPreview::TooLarge`] past the preview's limits.
    pub fn preview_command(&self, page: u32, id: &str, params: &Value) -> Result<CommandPreview> {
        match self.prepare_command_preview(page, id, params)? {
            Prepared::Work(work) => work.run(),
            Prepared::TooLarge(words) => Ok(CommandPreview::TooLarge(words)),
        }
    }
}
