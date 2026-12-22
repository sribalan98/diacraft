//! Test-only entry points of the snapping adapter.

use super::*;

/// [`snap`] by a policy, for the harness.
pub(in crate::snap) fn snap_with(policy: Policy, doc: &Document, page: &SnapPage, settings: &SnapSettings, query: &Query<'_>) -> Snapped {
    snap_in(policy, Extras::default(), doc, page, settings, query)
}
