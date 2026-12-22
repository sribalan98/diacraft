//! What a `Character` row says that a draw.io file has a place for, and whether it says something else.

use diacraft_mxfile::write_html::Script;

/// What a `Character` row says that a draw.io file has a place for, and whether it says something else.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct CharLook {
    pub(super) font: Option<String>,
    /// The size in px, rounded as it is written.
    pub(super) px: Option<String>,
    pub(super) colour: Option<String>,
    /// The text's opacity in percent, 100 when it is not transparent.
    pub(super) opacity: u32,
    /// Bold 1, italic 2, underline 4, strikethrough 8.
    pub(super) bits: u32,
    pub(super) script: Script,
    /// The row has a format the file has no place for.
    pub(super) lost: bool,
}

impl CharLook {
    /// Whether two runs are written the same.
    pub(super) fn same_written(&self, other: &CharLook) -> bool {
        (&self.font, &self.px, &self.colour, self.bits, self.script) == (&other.font, &other.px, &other.colour, other.bits, other.script)
    }
}
