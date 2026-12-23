//! A cap of this crate's that a package passed.

/// A cap of this crate's that a package passed. Each has a class word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitKind {
    /// Rows of the manifest ([`crate::Limits::max_manifest_entries`]).
    ManifestEntries,
    /// Bytes of XML parsed by one read or one side of a comparison ([`crate::Limits::max_xml_bytes`]).
    XmlBytes,
    /// Pages of the drawing, background pages included ([`crate::Limits::max_pages`]). The VSDX reader's class word.
    Pages,
    /// Style sheets ([`crate::Limits::max_styles`]). The VSDX reader's class word.
    Styles,
    /// Shapes on one page, those that stand for no shape of the drawing included ([`crate::Limits::max_shapes_per_page`]).
    ShapesInAPage,
    /// Shapes in the whole document ([`crate::Limits::max_shapes`]). The VSDX reader's class word.
    Shapes,
    /// Cells in the whole document ([`crate::Limits::max_cells`]). The VSDX reader's class word.
    Cells,
    /// Items kept in the model, over the whole document ([`crate::Limits::max_items`]). The VSDX reader's class word.
    Items,
    /// Bytes of text in the shapes, over the whole document ([`crate::Limits::max_text_bytes`]).
    TextBytes,
}

impl LimitKind {
    /// The class word.
    pub fn class(self) -> &'static str {
        match self {
            LimitKind::ManifestEntries => "too_many_manifest_entries",
            LimitKind::XmlBytes => "too_much_xml",
            LimitKind::Pages => "too_many_pages",
            LimitKind::Styles => "too_many_styles",
            LimitKind::ShapesInAPage => "too_many_shapes_in_a_page",
            LimitKind::Shapes => "too_many_shapes",
            LimitKind::Cells => "too_many_cells",
            LimitKind::Items => "too_many_items",
            LimitKind::TextBytes => "too_much_text",
        }
    }

    /// What the cap counts, in words.
    pub fn what(self) -> &'static str {
        match self {
            LimitKind::ManifestEntries => "rows in the manifest",
            LimitKind::XmlBytes => "bytes of XML in the parts read",
            LimitKind::Pages => "pages",
            LimitKind::Styles => "styles",
            LimitKind::ShapesInAPage => "shapes on one page",
            LimitKind::Shapes => "shapes",
            LimitKind::Cells => "cells",
            // A path point is a geometry row and its two cells, 29 items (`read::cost::ROW` and `ITEMS_PER_CELL`; a test holds the figure; it was 28
            // until the model's rows gained a slot for their extension data), so the default cap of 20,000,000 holds about 690,000 of
            // them at most (`limits::MAX_ITEMS`; a point with texts of its own takes up to 51).
            LimitKind::Items => {
                "items kept in the document (shapes, cells and text count, and each path point counts as 29 or more, so at most about 690000 path points fit the default limit)"
            }
            LimitKind::TextBytes => "bytes of text in the shapes",
        }
    }
}
