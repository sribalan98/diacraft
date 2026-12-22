//! Test-only readers of the target set a page last built.

use craft_snap as cs;

use super::TargetsCache;

impl TargetsCache {
    /// What the last target set built, for the measurements of `equal.rs`.
    pub(in crate::snap) fn report(&self) -> Option<cs::BuildReport> {
        self.held.lock().ok().and_then(|held| held.as_ref().map(|c| *c.built.targets.report()))
    }
}
