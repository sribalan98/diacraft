//! A hyperlink of a page: a `draw:a` round shapes, which is no shape itself.

/// A hyperlink of a page: a `draw:a` round shapes, which is no shape itself. The scan steps into it as the reader does (`read/elements/shapes/links.rs`): what stands in it is a shape
/// of the page, or of the group, that the hyperlink stands in.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ScanLink {
    /// The start tag: from its `<` to after its `>`.
    pub open: (usize, usize),
    /// Where the element ends.
    pub end: usize,
    /// Where the element's unit starts ([`super::ScanShape::lead`]).
    pub lead: usize,
    /// What its start tag sees of the namespace declarations in force on it.
    pub scope: u32,
    /// The hyperlink it stands in, by its place in [`super::ScanPage::links`], in the same page or group.
    pub outer: Option<u32>,
    /// The outermost hyperlink round it, or itself.
    pub outermost: u32,
}
