//! How the drawing was stored in the file it was read from.

/// How the drawing was stored in the file it was read from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// A file whose pages all hold their model as an element.
    Plain,
    /// A file with at least one page that holds its model as compressed text.
    Compressed,
    /// An SVG image that holds the file in its `content`.
    Svg,
    /// A PNG image that holds the file in a text chunk.
    Png,
    /// A bare `mxGraphModel` or `diagram` with no `mxfile` around it.
    Page,
}

impl Form {
    /// The word the engine's result gives for it: `plain`, `compressed`, `svg`, `png` or `page`.
    pub fn as_str(self) -> &'static str {
        match self {
            Form::Plain => "plain",
            Form::Compressed => "compressed",
            Form::Svg => "svg",
            Form::Png => "png",
            Form::Page => "page",
        }
    }
}
