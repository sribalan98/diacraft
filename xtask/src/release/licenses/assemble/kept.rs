//! A text of a crate that was kept, with the licences it was found to be.

use crate::release::licenses::files::{Found, is_notice_name};

/// A text of a crate that was kept, with the licences it was found to be.
pub(super) struct Kept {
    pub(super) found: Found,
    pub(super) classes: Vec<String>,
}

impl Kept {
    /// A licence text that no signature of this tool matches (a licence it has no words for, or a short note): it is listed as it is.
    pub(super) fn is_unrecognised(&self) -> bool {
        self.classes.is_empty() && !is_notice_name(self.found.rel.rsplit('/').next().unwrap_or(&self.found.rel))
    }
}
