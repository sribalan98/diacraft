//! The model's page as a save saw it: held by the pointer it was given, so that two are the same when they are the same page.

use diacraft_doc::Page;
use std::sync::Arc;

/// The model's page as a save saw it: held by the pointer it was given, so that two are the same when they are the same page.
#[derive(Clone, Debug)]
pub(crate) struct SavedPage(pub(super) Arc<Page>);

impl PartialEq for SavedPage {
    fn eq(&self, other: &SavedPage) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for SavedPage {}
