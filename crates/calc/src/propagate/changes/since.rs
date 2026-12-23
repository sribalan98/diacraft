//! The document an edit started from ([`Changes::since`](crate::propagate::changes::Changes)), shared.

use std::sync::Arc;

use diacraft_doc::Document;

/// The document an edit started from ([`Changes::since`](crate::propagate::changes::Changes)), shared. Two are equal when both say none, or both hold equal documents: it says what the
/// changes are measured from, and [`Debug`] does not print it.
#[derive(Clone, Default)]
pub struct Since(Option<Arc<Document>>);

impl Since {
    /// The document `doc`, as an edit's start.
    pub fn of(doc: &Document) -> Since {
        Since(Some(Arc::new(doc.clone())))
    }

    /// The document, if one is given.
    pub fn document(&self) -> Option<&Document> {
        self.0.as_deref()
    }
}

impl PartialEq for Since {
    fn eq(&self, other: &Since) -> bool {
        match (&self.0, &other.0) {
            (None, None) => true,
            (Some(a), Some(b)) => Arc::ptr_eq(a, b) || a == b,
            _ => false,
        }
    }
}

impl std::fmt::Debug for Since {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.0.is_some() { "Since(the document before)" } else { "Since(none)" })
    }
}
