//! The kinds of picture DiaCraft draws, told by the picture's own first bytes: **one table for the reader and
//! the writer**, so that a picture the writer writes reads back as the kind it was. The reader judges a picture by it (its content type, and the
//! `ForeignType` it gives the shape), and the writer types a new picture by it (the manifest row's media type, and the extension of the entry's
//! name).
//!
//! A picture is judged by its bytes and never by its name or by the media type a file says: PNG (0x89 `PNG`), JPEG (0xFF 0xD8), GIF (`GIF8`) and
//! BMP (`BM`) are bitmaps, and EMF (` EMF` at bytes 40 to 43) and WMF (the three first words) are metafiles. **SVG and WebP**
//! (`diacraft_doc::standin`) are held too, as bitmaps, with a PNG that stands for each in the frame. Another format (TIFF and the rest) is none of
//! these, and the reader keeps it as a placeholder. **A WMF is an `EnhMetaFile`**, as VSDX files name theirs. **An EMF is typed `image/emf`**, the media type [RFC 7903](https://www.rfc-editor.org/rfc/rfc7903.html) registers; the older
//! `image/x-emf` that other programs write is kept as the file has it on a row of an entry the writer does not write, and the reader takes both.

use diacraft_doc::standin::Original;

/// The name a picture read from a flat drawing's `office:binary-data` has as the model's `Media::part`: **no entry of any package**, so that a writer never names an entry or a link by
/// it (a flat drawing saved as a package wrote the picture as an entry called `office:binary-data` and linked it by that name, and two pictures were one name). A package
/// the writer makes names a picture by its own entry, `Pictures/image<n>.<ext>`.
pub(crate) const INLINE_PART: &str = "office:binary-data";

/// The six kinds, in the order the signatures are tried.
pub(crate) const KINDS: [PictureKind; 6] = [
    PictureKind { media: "image/png", ext: "png", foreign: "Bitmap" },
    PictureKind { media: "image/jpeg", ext: "jpg", foreign: "Bitmap" },
    PictureKind { media: "image/gif", ext: "gif", foreign: "Bitmap" },
    PictureKind { media: "image/bmp", ext: "bmp", foreign: "Bitmap" },
    PictureKind { media: "image/emf", ext: "emf", foreign: "EnhMetaFile" },
    PictureKind { media: "image/wmf", ext: "wmf", foreign: "EnhMetaFile" },
];

/// The kinds that a PNG stands in for.
const SVG: PictureKind = PictureKind { media: "image/svg+xml", ext: "svg", foreign: "Bitmap" };
const WEBP: PictureKind = PictureKind { media: "image/webp", ext: "webp", foreign: "Bitmap" };

/// What a picture's bytes say it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PictureKind {
    /// The media type, as a manifest row gives it.
    pub media: &'static str,
    /// The extension of a new entry's name.
    pub ext: &'static str,
    /// The `ForeignType` the shape a frame of this picture reads as has.
    pub foreign: &'static str,
}

/// What a picture's first bytes say, both ways a reader asks it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct KindTold {
    /// The kind it is held as ([`held_kind`]).
    pub held: Option<PictureKind>,
    /// Whether a PNG stands in for it in its frame: an SVG or WebP picture ([`Original::of_bytes`]).
    pub stands_in: bool,
}

fn kind_of(original: Original) -> PictureKind {
    match original {
        Original::Svg => SVG,
        Original::Webp => WEBP,
    }
}

/// The kind of a picture DiaCraft holds as a frame's, by its bytes: the six it draws, and SVG and WebP, which a PNG stands in for.
pub(crate) fn held_kind(bytes: &[u8]) -> Option<PictureKind> {
    picture_kind(bytes).or_else(|| Original::of_bytes(bytes).map(kind_of))
}

/// What the bytes say, judged once.
pub(crate) fn judge(bytes: &[u8]) -> KindTold {
    let original = Original::of_bytes(bytes);
    KindTold { held: picture_kind(bytes).or_else(|| original.map(kind_of)), stands_in: original.is_some() }
}

/// The kind a picture is written as: [`held_kind`], or an SVG by the type it was given when its bytes are XML text
/// ([`Original::of_media`]: a save carries it, and a placeholder stands in for it).
pub(crate) fn media_kind(media: &diacraft_doc::Media) -> Option<PictureKind> {
    picture_kind(&media.bytes).or_else(|| Original::of_media(media).map(kind_of))
}

/// The kind of a picture by its first bytes; `None` for a format DiaCraft does not draw.
pub(crate) fn picture_kind(bytes: &[u8]) -> Option<PictureKind> {
    let at = match bytes {
        [0x89, b'P', b'N', b'G', ..] => 0,
        [0xFF, 0xD8, ..] => 1,
        [b'G', b'I', b'F', b'8', ..] => 2,
        [b'B', b'M', ..] => 3,
        b if b.get(40..44) == Some(b" EMF") => 4,
        // A placeable metafile, and a standard one in memory and on disk.
        [0xD7, 0xCD, 0xC6, 0x9A, ..] | [1 | 2, 0, 9, 0, ..] => 5,
        _ => return None,
    };
    KINDS.get(at).copied()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/package/picturetype/tests.rs"]
mod tests;
