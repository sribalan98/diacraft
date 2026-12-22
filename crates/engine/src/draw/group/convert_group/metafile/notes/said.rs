//! Something shown differently, or left out.

use diacraft_metafile::Detail;
use diacraft_svg::read::NoteKind;

/// Something shown differently, or left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(in super::super::super) enum Said {
    /// What the SVG reader counts too, in its words.
    Reader(NoteKind),
    /// A clip that cut an item which is kept whole.
    Clip,
    /// Text of glyph indices or of a symbol font.
    NoLetters,
    /// A bitmap that does not decode.
    NoPicture,
    /// A gradient along a line.
    LineGradient,
    /// A bitmap drawn into a slanted box.
    Slanted,
    /// An item past what a drawing may hold.
    TooFar,
    /// What the reader of the metafile left out.
    Record(Detail),
}

impl Said {
    pub fn words(self) -> &'static str {
        match self {
            Said::Reader(kind) => kind.words(),
            Said::Clip => "a clip was dropped",
            Said::NoLetters | Said::Record(Detail::GlyphIndexText | Detail::FontMissing) => "text with no letters to give was left out",
            Said::NoPicture | Said::Record(Detail::BitmapUndecodable) => "a picture that cannot be read was left out",
            Said::LineGradient => "a line with a gradient has its first colour",
            Said::Slanted => "a slanted picture is drawn upright",
            Said::TooFar => "a part too far from the picture was left out",
            Said::Record(Detail::GdiFallback) => "the plain records of the file were used, as the picture used them",
            Said::Record(Detail::EmfPlusMisplaced) => "the plain records of the file were used, as its other records are out of place",
            Said::Record(Detail::RecordSkipped) => "records DiaCraft does not draw were left out",
            Said::Record(Detail::CutShort) => "the file is cut short",
            Said::Record(Detail::CapReached) => "the file holds more than DiaCraft draws",
        }
    }
}
