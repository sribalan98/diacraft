//! One part of the package that no model field reads, as it came: `Document.parts` holds one for each.

use super::Rel;
use crate::sheet::raw::RawAttrs;
use std::sync::Arc;

/// The manifest attribute that marks a [`Part`] as a blob that kept content names, and says the number it names it by.
pub const KEPT_BLOB: &str = "kept-blob";

/// Which format's rules a part, a record or a piece of kept data belongs to. A writer emits its own format's and sends the other's to its carrier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Format {
    /// A VSDX package's. Filled by the VSDX reader; written by the VSDX writer, carried by the `.odg` writer.
    Vsdx,
    /// An `.odg` package's. Filled by the `.odg` reader; written by the `.odg` writer, carried by the VSDX writer.
    Odf,
    /// An unknown-role part of a newer `.diacraft` (`docs/diacraft-format.md` 5.2). Filled and written back by its own reader and writer; no foreign
    /// writer emits it, and the carriers route it as DiaCraft data like other content the target cannot say, so it survives every Save As.
    Native,
}

/// What a part of the package is for. A writer that knows the role may treat the part specially (a macro project only into a macro-enabled type, a
/// thumbnail made again when the drawing changed); one that does not carries the bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PartRole {
    /// The package's thumbnail picture.
    Thumbnail,
    /// A macro project, kept as bytes: nothing parses or runs it.
    MacroProject,
    /// A macro project's signature.
    MacroSignature,
    /// A macro project's data part.
    MacroData,
    /// An embedded object's package or file.
    Embedding,
    /// A subdocument of an embedded object, as its own package entry.
    ObjectFile,
    /// The picture standing for an embedded object.
    ObjectReplacement,
    /// A digital signature.
    Signature,
    /// A custom XML item or its properties part.
    CustomXml,
    /// An embedded font.
    Font,
    /// Any other part: kept as bytes.
    Other,
}

/// One part of the package that no model field reads, as it came: `Document.parts` holds one for each. Filled by the readers (the VSDX reader's unheld
/// parts, the `.odg` reader's other package entries, the unknown roles); written back by the writer of the same [`Format`], and carried by
/// the other format's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    /// Whose rules the part belongs to.
    pub format: Format,
    /// The part's name in its package, verbatim.
    pub name: Arc<str>,
    /// Its media type (a content type, or a manifest's `manifest:media-type`).
    pub media_type: Arc<str>,
    /// What it is for.
    pub role: PartRole,
    /// The other attributes of the manifest row that named it, verbatim (an `.odg`'s; none for a VSDX part).
    pub manifest: RawAttrs,
    /// The relationships from this part.
    pub rels: Arc<Vec<Rel>>,
    /// Its bytes, as stored once inflated; shared by every clone.
    pub bytes: Arc<[u8]>,
}

/// A user-defined property of the document: VSDX's `custom.xml` and ODF's `meta:user-defined`, which share this shape. Filled by either reader, written by
/// the writer of the same format; the other format's writer writes it where it has a place for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomProp {
    /// The format the property came from.
    pub format: Format,
    /// Its name.
    pub name: Arc<str>,
    /// Its type, as the format spells it (`lpwstr`, `string`).
    pub value_type: Arc<str>,
    /// Its value, as text.
    pub value: Arc<str>,
    /// Its other attributes, verbatim.
    pub raw: RawAttrs,
}

impl Part {
    /// The part that holds blob `number` for the kept content that names it: of format [`Format::Native`] and role [`PartRole::Other`], named `name` (the entry the blob
    /// is written at), with `number` in its manifest under [`KEPT_BLOB`]. A write numbers its own blobs around the number, and writes the bytes under it.
    pub fn of_kept_blob(number: u32, name: &str, media_type: &str, bytes: Arc<[u8]>) -> Part {
        Part {
            format: Format::Native,
            name: Arc::from(name),
            media_type: Arc::from(media_type),
            role: PartRole::Other,
            manifest: RawAttrs::from_pairs([(KEPT_BLOB, number.to_string())]),
            rels: Arc::new(Vec::new()),
            bytes,
        }
    }

    /// The number of the blob this part holds for kept content, or `None` when it is no such part.
    pub fn kept_blob(&self) -> Option<u32> {
        if self.format != Format::Native {
            return None;
        }
        self.manifest.get(KEPT_BLOB)?.parse::<u32>().ok()
    }
}
