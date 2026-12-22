//! Why a picture was not drawn in full, in the order the report names the first of them.

/// Why a picture was not drawn in full, in the order the report names the first of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Detail {
    /// The EMF+ half could not be played, and the EMF records drew the picture.
    GdiFallback,
    /// An EMF+ header where an EMF+ file has none; the file was played as plain EMF.
    EmfPlusMisplaced,
    /// A record the crate does not draw.
    RecordSkipped,
    /// Text of glyph indices, not drawn.
    GlyphIndexText,
    /// A symbol font that cannot be found, so the text is not drawn. Set by `render`, which holds the fonts.
    FontMissing,
    /// A bitmap that cannot be decoded.
    BitmapUndecodable,
    /// A record that cut the walk short.
    CutShort,
    /// A cap was reached.
    CapReached,
}

impl Detail {
    /// The name gives it.
    pub fn name(self) -> &'static str {
        match self {
            Detail::GdiFallback => "gdi-fallback",
            Detail::EmfPlusMisplaced => "emfplus-misplaced",
            Detail::RecordSkipped => "record-skipped",
            Detail::GlyphIndexText => "glyph-index-text",
            Detail::FontMissing => "font-missing",
            Detail::BitmapUndecodable => "bitmap-undecodable",
            Detail::CutShort => "cut-short",
            Detail::CapReached => "cap-reached",
        }
    }
}
