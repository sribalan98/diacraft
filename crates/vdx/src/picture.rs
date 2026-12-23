//! Pictures: the base64 of a `Foreign` shape, and what its bytes are.

use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{ForeignData, Media, RawAttrs};
use diacraft_sheetxml::price::{arc_str, block, raw_attr_bytes};

use crate::base64;
use crate::error::Error;
use crate::reader::Reader;
use crate::report::{BINARY_INVALID, PICTURE_LEFT_OUT};

/// The attributes of a picture that mean the same in the model, whatever its bytes are.
const KEPT: [&str; 7] = ["ShowAsIcon", "ObjectWidth", "ObjectHeight", "MappingMode", "ExtentX", "ExtentY", "CompressionLevel"];

/// What a file's first bytes say it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Png,
    Jpeg,
    Gif,
    Tiff,
    Bmp,
    /// A bitmap with no file header: its first number is the size of the header it starts with.
    Bitmap,
    EnhancedMetafile,
    WindowsMetafile,
}

impl Kind {
    /// What `bytes` are, `None` for no picture.
    pub(crate) fn of(bytes: &[u8]) -> Option<Kind> {
        if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
            Some(Kind::Png)
        } else if bytes.starts_with(&[0xFF, 0xD8]) {
            Some(Kind::Jpeg)
        } else if bytes.starts_with(b"GIF8") {
            Some(Kind::Gif)
        } else if bytes.starts_with(&[0x49, 0x49, 0x2A, 0x00]) || bytes.starts_with(&[0x4D, 0x4D, 0x00, 0x2A]) {
            Some(Kind::Tiff)
        } else if bytes.starts_with(b"BM") {
            Some(Kind::Bmp)
        } else if bytes.starts_with(&[1, 0, 0, 0]) && bytes.get(40..44) == Some(b" EMF".as_slice()) {
            Some(Kind::EnhancedMetafile)
        } else if bytes.starts_with(&[0x01, 0x00, 0x09, 0x00])
            || bytes.starts_with(&[0x02, 0x00, 0x09, 0x00])
            || bytes.starts_with(&[0xD7, 0xCD, 0xC6, 0x9A])
        {
            Some(Kind::WindowsMetafile)
        } else {
            matches!(bytes.get(..4), Some([12 | 40 | 52 | 56 | 108 | 124, 0, 0, 0])).then_some(Kind::Bitmap)
        }
    }

    fn is_metafile(self) -> bool {
        matches!(self, Kind::EnhancedMetafile | Kind::WindowsMetafile)
    }

    /// The word of `CompressionType` for a file of this kind.
    fn compression(self) -> Option<&'static str> {
        match self {
            Kind::Png => Some("PNG"),
            Kind::Jpeg => Some("JPEG"),
            Kind::Gif => Some("GIF"),
            Kind::Tiff => Some("TIFF"),
            Kind::Bmp | Kind::Bitmap | Kind::EnhancedMetafile | Kind::WindowsMetafile => None,
        }
    }

    /// The extension and the media type of the picture the model keeps.
    fn media(self) -> (&'static str, &'static str) {
        match self {
            Kind::Png => ("png", "image/png"),
            Kind::Jpeg => ("jpg", "image/jpeg"),
            Kind::Gif => ("gif", "image/gif"),
            Kind::Tiff => ("tif", "image/tiff"),
            Kind::Bmp | Kind::Bitmap => ("bmp", "image/bmp"),
            Kind::EnhancedMetafile | Kind::WindowsMetafile => ("emf", "image/x-emf"),
        }
    }
}

impl Reader<'_> {
    /// Decodes the base64 of `el` within the limits of one item and of all of them. A text that does not decode, or is past a limit, is counted: `None`.
    pub(crate) fn decode(&mut self, el: &El) -> Result<Option<Vec<u8>>, Error> {
        let most = self.limits.binary_bytes.min(self.binary_left);
        // The bytes are paid for before they are made, by the length of the text they come from.
        let written = pieces(el).fold(0usize, |sum, piece| sum.saturating_add(piece.len()));
        let price = block((written / 4).saturating_mul(3).saturating_add(3).min(most));
        self.sheets.take_exact(price)?;
        let decoded = base64::decode(pieces(el), most);
        self.sheets.give_bytes(price);
        match decoded {
            Ok(bytes) => {
                self.binary_left = self.binary_left.saturating_sub(bytes.len());
                Ok(Some(bytes))
            }
            Err(_) => {
                self.notes.note(BINARY_INVALID, el.local());
                Ok(None)
            }
        }
    }

    /// The picture of a shape from its `ForeignData`, or `None` for one that is counted and left out.
    pub(crate) fn picture(&mut self, el: &El) -> Result<Option<ForeignData>, Error> {
        let foreign_type = el.attr("ForeignType");
        // An object or ink is left out by its word, and never decoded.
        if matches!(foreign_type, Some("Object" | "Ink")) {
            self.notes.note(PICTURE_LEFT_OUT, foreign_type.unwrap_or_default());
            return Ok(None);
        }
        let Some(bytes) = self.decode(el)? else { return Ok(None) };
        let compression = el.attr("CompressionType");
        let bare = matches!(foreign_type, None | Some("Bitmap")) && matches!(compression, None | Some("None"));
        let kind = Kind::of(&bytes).filter(|kind| *kind != Kind::Bitmap || bare);
        if kind == Some(Kind::WindowsMetafile) {
            self.notes.note(PICTURE_LEFT_OUT, "MetaFile");
            return Ok(None);
        }
        // A bitmap with no file header gets the one it lacks: a header that cannot be one makes it no picture.
        let header = if kind == Some(Kind::Bitmap) { diacraft_metafile::bmp_file_header(&bytes) } else { None };
        let Some(kind) = kind.filter(|kind| *kind != Kind::Bitmap || header.is_some()) else {
            self.notes.note(PICTURE_LEFT_OUT, foreign_type.unwrap_or_default());
            return Ok(None);
        };
        if misnamed(kind, foreign_type, compression) {
            match compression {
                Some(word) if !kind.is_metafile() => self.notes.bad_value("CompressionType", word),
                _ => self.notes.bad_value("ForeignType", foreign_type.unwrap_or_default()),
            }
        }
        let header = header.as_ref().map_or(&[][..], |header| header.as_slice());
        let length = header.len().saturating_add(bytes.len());
        self.sheets.take_exact(arc_str(length))?;
        let bytes: Arc<[u8]> = header.iter().chain(bytes.iter()).copied().collect::<Vec<u8>>().into();
        self.pictures = self.pictures.saturating_add(1);
        let (extension, content_type) = kind.media();
        let part: Arc<str> = Arc::from(format!("pictures/picture{}.{extension}", self.pictures));
        let mut attrs = RawAttrs::from_pairs([("ForeignType", if kind.is_metafile() { "EnhMetaFile" } else { "Bitmap" })]);
        if let Some(word) = kind.compression() {
            attrs.push("CompressionType", word);
        }
        self.keep_attributes(el, &KEPT, &mut attrs)?;
        self.sheets.take_bytes(
            block(std::mem::size_of::<ForeignData>())
                .saturating_add(block(std::mem::size_of::<Media>()))
                .saturating_add(arc_str(part.len()))
                .saturating_add(arc_str(content_type.len()))
                .saturating_add(raw_attr_bytes(0, 16, 16).saturating_mul(2)),
        )?;
        let media = Media { part, content_type: Arc::from(content_type), bytes };
        Ok(Some(ForeignData { attrs, picture: Some(Arc::new(media)), ..ForeignData::default() }))
    }
}

/// The pieces of text an element holds, which are one text.
pub(crate) fn pieces(el: &El) -> impl Iterator<Item = &str> + Clone {
    el.children.iter().filter_map(|node| match node {
        Node::Text(text) | Node::CData(text) => Some(text.as_str()),
        _ => None,
    })
}

/// Whether a picture's words name another kind of file than `kind`. Either metafile word over the other metafile is not one: the files of the format's own
/// application do it.
fn misnamed(kind: Kind, foreign_type: Option<&str>, compression: Option<&str>) -> bool {
    if kind.is_metafile() {
        return foreign_type == Some("Bitmap");
    }
    matches!(foreign_type, Some("MetaFile" | "EnhMetaFile")) || compression.is_some_and(|word| word != kind.compression().unwrap_or("None"))
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/vdx/src/picture/tests.rs"]
mod tests;
