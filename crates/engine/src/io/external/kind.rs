//! The kinds of data a paste takes from another program.

use super::{MAX_DRAWIO_BYTES, MAX_LIST_BYTES, MAX_SCENE_BYTES};
use crate::draw::MAX_TEXT_CHARS;
use crate::draw::pictures::MAX_PICTURE_BYTES;

/// The most bytes of an HTML or RTF document a paste reads.
pub const MAX_MARKUP_BYTES: usize = 16 * 1024 * 1024;

/// The most bytes of plain text: four for each of the most characters, a CR before each line, a byte order mark and a NUL.
pub const MAX_TEXT_BYTES: usize = MAX_TEXT_CHARS * 8 + 8;

/// The most bytes of an SVG a paste reads.
pub const MAX_SVG_BYTES: usize = 16 * 1024 * 1024;

/// The kinds of data a paste takes from another program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Svg,
    Emf,
    Wmf,
    Png,
    /// A packed device-independent bitmap: a header, its masks and colour table, and the pixels (`CF_DIB`, `CF_DIBV5`).
    Dib,
    /// A BMP file.
    Bmp,
    Tiff,
    Jpeg,
    /// A GIF, kept as it is and drawn as a placeholder.
    Gif,
    /// Windows' `HTML Format`: UTF-8 behind a header of byte offsets.
    CfHtml,
    /// An HTML document or fragment, in UTF-8 or, with a byte order mark, UTF-16.
    Html,
    Rtf,
    Text,
    /// Windows' `CF_HDROP`: a `DROPFILES` header and a list of paths.
    DropFiles,
    /// A list of URIs (`text/uri-list`, a macOS file URL, or a file manager's list).
    UriList,
}

impl Kind {
    /// The most bytes of this kind that are read.
    #[expect(clippy::cast_possible_truncation, reason = "MAX_PICTURE_BYTES is 64 MiB, which fits usize on a 32-bit target")]
    pub fn cap(self) -> usize {
        match self {
            Kind::Svg => MAX_SVG_BYTES,
            Kind::Emf | Kind::Wmf | Kind::Png | Kind::Dib | Kind::Bmp | Kind::Tiff | Kind::Jpeg | Kind::Gif => MAX_PICTURE_BYTES as usize,
            Kind::CfHtml | Kind::Html | Kind::Rtf => MAX_MARKUP_BYTES,
            // A diagram's XML and a scene come as text; other text is held to its own cap once it is known to be neither.
            Kind::Text => MAX_TEXT_BYTES.max(MAX_DRAWIO_BYTES).max(MAX_SCENE_BYTES),
            Kind::DropFiles | Kind::UriList => MAX_LIST_BYTES,
        }
    }

    /// What it is called in a message.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Svg => "SVG drawing",
            Kind::Emf => "EMF picture",
            Kind::Wmf => "WMF picture",
            Kind::Png => "PNG picture",
            Kind::Dib => "bitmap",
            Kind::Bmp => "BMP picture",
            Kind::Tiff => "TIFF picture",
            Kind::Jpeg => "JPEG picture",
            Kind::Gif => "GIF picture",
            Kind::CfHtml | Kind::Html => "HTML",
            Kind::Rtf => "rich text",
            Kind::Text => "text",
            Kind::DropFiles | Kind::UriList => "list of files",
        }
    }
}
