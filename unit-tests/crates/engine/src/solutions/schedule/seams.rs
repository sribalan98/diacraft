//! Seams of the Schedule stencils that the tests reach.

use super::timeline;

/// Whether the built-in master `id` follows another shape and so refuses a drop on a page with nothing to follow: the expanded timeline and the synchronised milestone and
/// interval. A test that drops every master on a bare page passes them over, as it passes over a Separator.
pub fn follows_another(id: &str) -> bool {
    matches!(timeline::Role::of(id), Some(timeline::Role::Expanded | timeline::Role::SyncMilestone | timeline::Role::SyncInterval))
}
