//! What a copy depends on besides the shape and its master: the parts a cell is resolved through.

use diacraft_doc::{ColorEntry, Document, SharedVec, Sheet, Style, Theme};
use std::sync::Arc;

/// What a copy depends on besides the shape and its master: the parts a cell is resolved through. A copy is given again only where these are the very ones.
#[derive(Clone, Debug)]
pub(super) struct Context {
    pub(super) styles: SharedVec<Arc<Style>>,
    themes: SharedVec<Arc<Theme>>,
    colors: Arc<Vec<ColorEntry>>,
    pub(super) sheet: Arc<Sheet>,
}

impl Context {
    pub(super) fn of(doc: &Document) -> Context {
        Context { styles: doc.styles.clone(), themes: doc.themes.clone(), colors: Arc::clone(&doc.colors), sheet: Arc::clone(&doc.sheet) }
    }

    pub(super) fn is(&self, doc: &Document) -> bool {
        self.styles.is_same_list_as(&doc.styles)
            && self.themes.is_same_list_as(&doc.themes)
            && Arc::ptr_eq(&self.colors, &doc.colors)
            && Arc::ptr_eq(&self.sheet, &doc.sheet)
    }
}
