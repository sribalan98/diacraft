//! What an outline is asked for.

use super::super::MAX_OUTLINE_LINES;

/// What an outline is asked for.
#[derive(Clone, Debug)]
pub struct Options {
    /// Also the groups leaves out for this kind of sheet.
    pub all: bool,
    /// Only the sections with these names (the `section` or the `label` of an answer, in any letter case, spaces ignored).
    pub only: Option<Vec<String>>,
    /// The most lines the outline lists: [`MAX_OUTLINE_LINES`] unless a test asks for fewer.
    pub max_lines: u64,
}

impl Default for Options {
    fn default() -> Options {
        Options { all: false, only: None, max_lines: MAX_OUTLINE_LINES }
    }
}
