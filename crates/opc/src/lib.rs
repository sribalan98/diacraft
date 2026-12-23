//! DiaCraft OPC: a bounded, safe reader and writer of the Open Packaging Conventions package that every `.vsdx` is.
//!
//! [`Package::read`] gives every part of a file with its content type and relationships, or an [`OpcError`] whose
//! [`class`](OpcError::class) is a word, and [`PackageWriter`] writes a package. The ZIP archive
//! and the XML tree are `diacraft-container`'s, the calendar of [`dates`] is `jiff`'s, and the drawing (which part is the document, what
//! a page is) is the `vsdx` crate's. The rules are those, and every limit is a constant of [`limits`]. Files are
//! hostile: names are keys that never reach a file system, no DTD or entity is read, nothing panics, and a part's bytes come back
//! unchanged. [`Package::read`] says what a hostile package can cost, [`Package::content_type`] that a
//! type is only a label, and `docs/provenance.md` what came from DeckCraft's `pptx` crate.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod dates;
pub mod limits;
pub mod name;

mod archive;
mod content_types;
mod error;
mod package;
mod rels;
#[cfg(not(any(test, feature = "test-support")))]
mod test_support;
mod write;

/// The bounded XML tree of every part this crate parses, and its writer: the container crate's (`diacraft_container::xml`), under the
/// names it always had here.
pub mod xml {
    pub use diacraft_container::xml::{
        ChildSpans, El, Node, ParseSize, SpanKind, XmlLimits, XmlWriteError, child_spans, parse, parse_size, parse_with, split_document, to_bytes,
        write_element,
    };
}

pub use content_types::{CONTENT_TYPES_ITEM, ContentTypes};
pub use error::{ErrorKind, OpcError, Warning, XmlError};
pub use limits::*;
pub use package::Package;
pub use rels::{Rel, Rels, TargetMode};
pub use test_support::work;
pub use write::{PackageWriter, WriteError, item_name};

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/opc/test_support.rs"]
pub mod test_support;
