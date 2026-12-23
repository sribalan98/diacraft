//! Why a package is refused, and what was odd about one that was read, as data with a class word a harness compares instead of wording.
//!
//! The classes are: the container's (the VSDX reader's) and ODF's own (`missing_manifest`, `manifest_malformed`,
//! `not_a_drawing`, `no_drawing_content`, `encrypted_package`). A cap of this crate's has a class of its own ([`LimitKind`]). The warning classes
//! `mimetype_irregular`, `manifest_incomplete` and `manifest_lists_missing_file` are the spec's; the others are this crate's.
//!
//! Names, media types and messages come from the file, which is hostile: [`Display`](fmt::Display) escapes them and cuts them short, so an error
//! shown in a log or a dialog cannot carry control characters or terminal escapes, nor be as long as the file.

mod limit_kind;
mod mimetype_fault;
mod warning;

pub use limit_kind::LimitKind;
pub use mimetype_fault::MimetypeFault;
pub use warning::Warning;

use diacraft_container::{ContainerError, XmlError};
use std::fmt;

/// The longest piece of the file a message repeats, in characters.
const MOST_SHOWN: usize = 64;

/// What a caller shows a person, in three values, as the VSDX reader's `ErrorKind` does: [`OdgError::class`] is for harnesses that compare
/// words; this is for people.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    /// Not something this reader reads as a drawing: not a ZIP, not an OpenDocument package, not a drawing, protected by a password, or
    /// compressed in a way the format does not allow.
    NotAPackage,
    /// A package, but past a limit. A larger [`Limits`](crate::Limits) may open it.
    TooBig,
    /// A package that contradicts itself or the format: damaged, truncated, or holding a name or XML that is refused.
    Damaged,
}

/// What a package that holds no drawing lacks ([`OdgError::NoDrawingContent`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missing {
    /// The package has no `content.xml`.
    ContentPart,
    /// `content.xml` has no `office:body`, or its body holds no `office:drawing`.
    DrawingBody,
    /// A flat drawing has no `office:body`, or its body holds no `office:drawing`.
    FlatBody,
}

/// Why a package was not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OdgError {
    /// The archive: not a ZIP, damaged, a refused name, or past one of the container's limits. The class is the container's.
    Container(ContainerError),
    /// No `META-INF/manifest.xml`. Class `missing_manifest`.
    MissingManifest,
    /// A manifest that is not well-formed, or whose root is not `manifest:manifest` in the manifest's namespace. Class
    /// `manifest_malformed`. A manifest with a DTD or past an XML limit is [`OdgError::Xml`], with the XML class.
    ManifestMalformed { detail: String },
    /// The package's media type (the manifest's root row, else `mimetype`) is not a drawing's or a drawing template's. Class
    /// `not_a_drawing`. `media_type` is what the package says, cut short.
    NotADrawing { media_type: String },
    /// No `content.xml`, or a `content.xml` whose body holds no `office:drawing`, so no pages. Class
    /// `no_drawing_content` for both; [`Missing`] says which, and the message fits it. The package reader keeps every
    /// part as bytes and does not give this; the drawing's reader does.
    NoDrawingContent { missing: Missing },
    /// The manifest marks a file as encrypted or holds keys for recipients, or an entry is flagged encrypted in the archive. Class
    /// `encrypted_package`. Refused before any entry but the manifest is inflated.
    EncryptedPackage,
    /// An XML part this crate parses could not be read: a DTD or an entity, or past an XML limit. The class is the XML one.
    Xml { part: String, error: XmlError },
    /// A cap of this crate's passed: the cap and its number.
    Limit { kind: LimitKind, max: u64 },
    /// An XML file that is read as a flat drawing and whose root is not `office:document` in the office namespace. Class `xml_malformed`, as R5
    /// says of a root that is not the expected one. `root` is the name the file gives it, cut short.
    UnexpectedFlatRoot { root: String },
    /// One of the four XML parts has a root other than its fixed one (`office:document-content`, `office:document-styles`,
    /// `office:document-meta`, `office:document-settings`, matched by namespace). Class `xml_malformed`, as R5 says.
    UnexpectedRoot { part: &'static str },
    /// A comparison of two drawings would have to make more than `max` bytes of copies on one side to put the drawing in the form of the other (`compare_content`):
    /// a picture a package names, once for each frame that names it (counted as the base64 it makes), the declarations of a prefix given to each
    /// element that leaves the root of its part, the picture data a flat file holds, and the attributes of a part's root put on the joined one. Class
    /// `too_much_xml`. Refused before any copy is made.
    CompareCopies { max: u64 },
    /// More of something than allows in one place: path commands in a page, or pairs in one `draw:points`. Class
    /// `xml_too_complex`, as E7 says. `what` says what, `max` is the cap.
    TooComplex { what: &'static str, max: u64 },
    /// The document the reader built is past a cap of the model: a write the model refused, or `Document::check_limits` afterwards. The
    /// reader checks each of the model's caps before it stores what the cap counts (sections, rows, cells in one place by way of tab stops,
    /// pages, styles, shapes), so this answer means a cap it missed. Class `model_limit`, the VSDX reader's word.
    Model(diacraft_doc::DocError),
}

impl OdgError {
    /// The class word: the container's for the archive, the spec's ODF words, the XML ones, or the cap's.
    pub fn class(&self) -> &'static str {
        match self {
            OdgError::Container(e) => e.class(),
            OdgError::MissingManifest => "missing_manifest",
            OdgError::ManifestMalformed { .. } => "manifest_malformed",
            OdgError::NotADrawing { .. } => "not_a_drawing",
            OdgError::NoDrawingContent { .. } => "no_drawing_content",
            OdgError::EncryptedPackage => "encrypted_package",
            OdgError::Xml { error, .. } => error.class(),
            OdgError::Limit { kind, .. } => kind.class(),
            OdgError::CompareCopies { .. } => "too_much_xml",
            OdgError::UnexpectedRoot { .. } | OdgError::UnexpectedFlatRoot { .. } => "xml_malformed",
            OdgError::TooComplex { .. } => "xml_too_complex",
            OdgError::Model(_) => "model_limit",
        }
    }

    /// Which of three things a person is told ([`ErrorKind`]).
    pub fn kind(&self) -> ErrorKind {
        match self {
            OdgError::Container(e) => match e {
                ContainerError::NotZip | ContainerError::UnsupportedCompression { .. } | ContainerError::EncryptedPackage { .. } => {
                    ErrorKind::NotAPackage
                }
                ContainerError::ZipRatioExceeded { .. }
                | ContainerError::PartTooLarge { .. }
                | ContainerError::PackageTooLarge { .. }
                | ContainerError::TooManyParts { .. }
                | ContainerError::OutOfMemory { .. } => ErrorKind::TooBig,
                ContainerError::Xml { error, .. } => xml_kind(error),
                ContainerError::ZipCorrupt { .. }
                | ContainerError::PathTraversal { .. }
                | ContainerError::InvalidPartName { .. }
                | ContainerError::DuplicatePart { .. } => ErrorKind::Damaged,
            },
            OdgError::MissingManifest | OdgError::NotADrawing { .. } | OdgError::EncryptedPackage | OdgError::UnexpectedFlatRoot { .. } => {
                ErrorKind::NotAPackage
            }
            OdgError::ManifestMalformed { .. } | OdgError::NoDrawingContent { .. } | OdgError::UnexpectedRoot { .. } => ErrorKind::Damaged,
            OdgError::Xml { error, .. } => xml_kind(error),
            OdgError::Limit { .. } | OdgError::CompareCopies { .. } | OdgError::TooComplex { .. } | OdgError::Model(_) => ErrorKind::TooBig,
        }
    }
}

impl From<ContainerError> for OdgError {
    /// The archive's error as this crate's. An entry the archive flags as encrypted is the same refusal as a manifest that says so: a person
    /// is told the drawing is protected, whichever said it.
    fn from(error: ContainerError) -> Self {
        match error {
            ContainerError::EncryptedPackage { .. } => OdgError::EncryptedPackage,
            other => OdgError::Container(other),
        }
    }
}

impl fmt::Display for OdgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OdgError::Container(e) => write!(f, "{e}"),
            OdgError::MissingManifest => write!(f, "this is not an OpenDocument package: it has no META-INF/manifest.xml"),
            OdgError::ManifestMalformed { detail } => write!(f, "the package's manifest cannot be read: {}", shown_escaped(detail).escape_debug()),
            OdgError::NotADrawing { media_type } => {
                write!(f, "this is not a drawing: the package says it is \"{}\"", shown_escaped(media_type).escape_debug())
            }
            OdgError::NoDrawingContent { missing: Missing::ContentPart } => write!(f, "the package holds no drawing: it has no content.xml"),
            OdgError::NoDrawingContent { missing: Missing::DrawingBody } => {
                write!(f, "the package holds no drawing: the body of its content.xml holds no office:drawing")
            }
            OdgError::NoDrawingContent { missing: Missing::FlatBody } => {
                write!(f, "the document holds no drawing: it has no office:body, or its body holds no office:drawing")
            }
            OdgError::UnexpectedFlatRoot { root } => {
                write!(f, "this XML file is not an OpenDocument drawing: its root is \"{}\", not office:document", shown_escaped(root).escape_debug())
            }
            OdgError::EncryptedPackage => {
                write!(f, "the drawing is password-protected, and DiaCraft cannot open protected drawings yet")
            }
            OdgError::Xml { part, error } => write!(f, "\"{}\": {error}", shown_escaped(part).escape_debug()),
            OdgError::Limit { kind, max } => write!(f, "the package holds more than {max} {}", kind.what()),
            OdgError::CompareCopies { max } => write!(
                f,
                "comparing these drawings would have to copy more than {max} bytes (a picture named by many frames, a long address given to many elements, or picture data) to put one in the form of the other"
            ),
            OdgError::UnexpectedRoot { part } => write!(f, "\"{part}\" does not hold what an OpenDocument package's {part} holds"),
            OdgError::TooComplex { what, max } => write!(f, "the drawing holds more than {max} {what}"),
            OdgError::Model(e) => write!(f, "the drawing is past a limit of the document: {e}"),
        }
    }
}

impl std::error::Error for OdgError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            OdgError::Container(e) => Some(e),
            OdgError::Xml { error, .. } => Some(error),
            OdgError::Model(e) => Some(e),
            _ => None,
        }
    }
}

/// `text` cut to [`MOST_SHOWN`] characters, with `…` when it was cut; control characters stay for the caller to escape.
pub(crate) fn shown_escaped(text: &str) -> String {
    let mut out: String = text.chars().take(MOST_SHOWN).collect();
    if text.chars().nth(MOST_SHOWN).is_some() {
        out.push('…');
    }
    out
}

fn xml_kind(error: &XmlError) -> ErrorKind {
    match error {
        XmlError::Malformed { .. } | XmlError::EntityRefused { .. } => ErrorKind::Damaged,
        XmlError::TooDeep { .. } | XmlError::TooManyNodes { .. } | XmlError::AttributeTooLarge { .. } => ErrorKind::TooBig,
    }
}
