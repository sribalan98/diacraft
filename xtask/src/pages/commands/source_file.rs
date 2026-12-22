//! One source file that holds commands.

/// The text of a source file, with LF line ends, and where it is.
#[derive(Debug)]
pub(super) struct SourceFile {
    /// The path from the root of the repository, with `/`.
    pub(super) rel: String,
    /// The module of the engine's commands the file belongs to; empty for the window's table.
    pub(super) module: String,
    pub(super) text: String,
}
