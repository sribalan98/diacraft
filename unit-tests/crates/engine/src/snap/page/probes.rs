//! Test-only readers of a snap page.

use super::SnapPage;

impl SnapPage {
    /// What the last target set built (`adapter.rs`).
    pub(in crate::snap) fn target_report(&self) -> Option<craft_snap::BuildReport> {
        self.targets.report()
    }

    /// The indexed shapes, for the harness's own reading of a page.
    pub(in crate::snap) fn items_for_test(&self) -> &[crate::snap::index::Item] {
        self.shapes.get().map_or(&[], |s| s.items())
    }
}
