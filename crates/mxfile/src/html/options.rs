//! What a label is read against: the cell it belongs to.

/// What a label is read against: the cell it belongs to.
#[derive(Debug, Clone, Copy)]
pub struct Options<'a> {
    /// The cell's `fontSize` in px: an `em` in a label's `style` is a multiple of it (S-R25). A value that is no size is 12, the shape's default (S-R7).
    pub font_px: f64,
    /// The model's `math="1"` (S-R27): a label with text between `$$` and `$$` is counted in `drawio_math_shown_as_text`.
    pub math: bool,
    /// The cell's id as the file wrote it, to name the cell in a case of a warning; empty for none.
    pub cell: &'a str,
    /// Each line feed in the text of an HTML label is a line break, as draw.io has it for a cell whose style has no `nl2Br=0` (S-R26). Off, it is white space, as in HTML.
    pub line_feeds_break: bool,
}

impl Default for Options<'_> {
    fn default() -> Self {
        Options { font_px: 12.0, math: false, cell: "", line_feeds_break: false }
    }
}
