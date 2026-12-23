//! The theme preview, made ready: the drawing as it is, shared, and what to apply to it.

use super::THEME_ID;
use crate::error::Result;
use crate::theme::{self, Base, PreviewChoice};
use diacraft_doc::Document;
use std::sync::Arc;

/// The theme preview, made ready: the drawing as it is, shared, and what to apply to it.
pub(super) struct ThemeWork {
    pub(super) doc: Arc<Document>,
    pub(super) page: u32,
    pub(super) choice: PreviewChoice,
    pub(super) base: Base,
}

impl ThemeWork {
    /// The copy with the theme applied to it: the work that costs.
    pub(super) fn run(self) -> Result<theme::Preview> {
        theme::made_preview(&self.doc, &[self.page], self.choice, self.base).map_err(|e| e.into_engine(THEME_ID))
    }
}
