//! What a line is.

/// What a line is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    /// The title of a section.
    Header,
    /// A cell on a line of its own: a cell of a display group, or one of Geometry's five.
    Cell,
    /// The titles of the columns of a section of rows.
    Titles,
    /// A row.
    Row,
    /// How many rows the outline does not list.
    Note,
}

impl LineKind {
    pub fn word(self) -> &'static str {
        match self {
            LineKind::Header => "header",
            LineKind::Cell => "cell",
            LineKind::Titles => "titles",
            LineKind::Row => "row",
            LineKind::Note => "note",
        }
    }
}
