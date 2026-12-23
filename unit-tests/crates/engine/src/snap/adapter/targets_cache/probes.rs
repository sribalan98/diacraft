//! Test-only readers of the target sets a page last built.

use craft_snap as cs;

use super::TargetsCache;

impl TargetsCache {
    /// What the target sets built: the one with shapes when there is one, else the one without.
    pub(in crate::snap) fn report(&self) -> Option<cs::BuildReport> {
        let held = self.held.lock().ok()?;
        held.get(1).and_then(Option::as_ref).or_else(|| held.first().and_then(Option::as_ref)).map(|c| *c.built.targets.report())
    }
}
