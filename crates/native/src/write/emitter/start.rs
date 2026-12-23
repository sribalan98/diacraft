//! The start of a write: the preview checked, the native parts split off and the emitter made.

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_container::Work;
use diacraft_container::zip::ArchiveWriter;
use diacraft_doc::{Document, Format, Part, SharedVec};

use crate::error::NativeError;
use crate::limits::Limits;

use super::super::WriteOptions;
use super::super::meter::Meter;
use super::super::prior::Prior;
use super::super::shared_table::SharedTable;
use super::{Emitter, Native, PNG_SIGNATURE, PREVIEW_MAX, Parts, Pipe, Preview, native_of};

/// What the emitter starts with besides its document: the meter, what the package's work has done, and the package it copies from.
pub(super) struct Starting<'p> {
    pub(super) meter: Meter,
    pub(super) work: Work,
    pub(super) prior: Option<Prior<'p>>,
}

impl<'a, 'p, 'l, 's, 'e> Emitter<'a, 'p, 'l, 's, 'e> {
    /// An emitter holding the options and document, the lane, the numbering table, the native parts, the state bytes, and what it starts with.
    pub(super) fn new(
        options: &'a WriteOptions,
        doc: &'a Document,
        pipe: Option<Pipe<'l, 's, 'e>>,
        table: SharedTable,
        natives: Vec<Native>,
        state: Vec<u8>,
        starting: Starting<'p>,
    ) -> Emitter<'a, 'p, 'l, 's, 'e> {
        Emitter {
            writer: ArchiveWriter::new().tight(),
            pipe,
            meter: starting.meter,
            options,
            doc,
            table,
            natives,
            state,
            prior: starting.prior,
            lists: None,
            pages: Parts::default(),
            masters: Parts::default(),
            preview: Preview::None,
            kept_preview: Vec::new(),
            work: starting.work,
            document_stamp: None,
            copied: 0,
            inflated: 0,
            ahead: 0,
            failure: None,
        }
    }
}

/// The preview picture the options carry is a PNG, and no larger than a preview may be.
pub(super) fn check_preview(preview: Option<&[u8]>) -> Result<(), NativeError> {
    if let Some(preview) = preview {
        if !preview.starts_with(&PNG_SIGNATURE) {
            return Err(NativeError::Unwritable("the preview is not a PNG picture"));
        }
        if preview.len() > PREVIEW_MAX {
            return Err(NativeError::TooLarge("the preview picture is larger than a preview may be"));
        }
    }
    Ok(())
}

/// The parts of unknown roles as the package writes them, and the document the codec sees without them.
pub(super) fn split_natives<'a>(doc: &'a Document, limits: &Limits) -> Result<(Vec<Native>, Cow<'a, Document>), NativeError> {
    // A part of format `native` that holds a blob for kept content (5.3) is a `part` element of the document part, which names the blob under the number the content names; the
    // others are the parts of unknown roles.
    let is_native = |p: &&Arc<Part>| p.format == Format::Native && p.kept_blob().is_none();
    let mut natives: Vec<Native> = Vec::new();
    for part in doc.parts.iter().filter(is_native) {
        natives.push(native_of(part, limits)?);
    }
    // The parts of unknown roles are written at their own paths and not as `part` elements of the document part (3.14): the codec never sees them.
    let working: Cow<'a, Document> = if natives.is_empty() {
        Cow::Borrowed(doc)
    } else {
        let mut copy = doc.clone();
        copy.parts = SharedVec::from_vec(doc.parts.iter().filter(|p| !is_native(p)).cloned().collect());
        Cow::Owned(copy)
    };
    Ok((natives, working))
}
