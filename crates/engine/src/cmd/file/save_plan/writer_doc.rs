//! The drawing a VSDX save gives its writer, which a step of the save may put a copy of its own in the place of.

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_doc::Document;

use crate::error::Result;

/// A drawing the writer is given, kept either shared with the settled drawing or owned by the copy a step made.
pub(super) enum WriterDoc {
    Shared(Arc<Document>),
    Owned(Box<Document>),
}

impl WriterDoc {
    /// The drawing the writer is given.
    pub(super) fn doc(&self) -> &Document {
        match self {
            WriterDoc::Shared(doc) => doc,
            WriterDoc::Owned(doc) => doc,
        }
    }

    /// Takes the drawing that `change` makes of this one, when it makes another, and says whether this is a copy of a step's now.
    pub(super) fn change(&mut self, change: impl for<'d> FnOnce(&'d Document) -> Result<Cow<'d, Document>>) -> Result<bool> {
        let changed = match change(self.doc())? {
            Cow::Owned(changed) => Some(changed),
            Cow::Borrowed(_) => None,
        };
        if let Some(changed) = changed {
            *self = WriterDoc::Owned(Box::new(changed));
        }
        Ok(matches!(self, WriterDoc::Owned(_)))
    }
}
