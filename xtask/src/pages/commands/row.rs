//! One command as a row of a table.

use super::kind::Kind;

/// What a table says of one command.
#[derive(Debug, Clone)]
pub(super) struct Row {
    pub(super) id: String,
    pub(super) label: String,
    /// The menu place, outermost first; empty for a command that is in no menu.
    pub(super) menu: Vec<String>,
    pub(super) shortcut: Option<String>,
    pub(super) params: String,
    /// `None` for a window command, which is not of either kind.
    pub(super) kind: Option<Kind>,
    /// The module of the engine's commands that declares it; empty for a window command.
    pub(super) module: String,
}
