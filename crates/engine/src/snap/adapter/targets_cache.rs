//! The target sets a page last built: the last with its shapes and the last without, and what each was built for.

use std::sync::Mutex;

use craft_snap as cs;

use super::Cached;

/// What a built set of targets takes in memory for each thing it holds, in bytes: **measured** by the heap less its free room, nine pages of 10,000 shapes in one process,
/// the first page left out (`reads.rs`: `measure_what_a_kept_read_holds`, run with `--ignored --nocapture`). **An object costs 604 to 675 bytes for upright shapes and
/// 1,123 to 1,196 for turned ones** once the first query has made the library's own indexes of its lines; the report does not say which are turned, so every object is priced
/// a third over the dearer. A point is 43 bytes as built and a line 65, priced at 160 and 240 (several times the
/// built figure, for the indexes a query makes of them: the adapter gives a page's lines a handful of guides and margins, and points only for a shape whose corners are no
/// rectangle). The adapter makes no path, and a path is priced as it was (a guess); each price is pinned by a test.
pub(super) const BYTES_PER_OBJECT: usize = 1_600;

pub(super) const BYTES_PER_POINT: usize = 160;

pub(super) const BYTES_PER_LINE: usize = 240;

pub(super) const BYTES_PER_PATH: usize = 96;

pub(super) const BYTES_PER_PATH_ELEMENT: usize = 48;

/// The target sets a page last built: the last with its shapes and the last without, and what each was built for.
#[derive(Default)]
pub(in crate::snap) struct TargetsCache {
    pub(super) held: Mutex<[Option<Cached>; 2]>,
    /// How many sets were built for this page: a drag's moves are one.
    pub(super) builds: std::sync::atomic::AtomicUsize,
}

impl TargetsCache {
    pub(in crate::snap) fn builds(&self) -> usize {
        self.builds.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// What the held target sets take in memory, in bytes, **estimated** from the library's count of what they hold (objects, lines, points, paths and their elements) at the
    /// prices below ([`price`]).
    pub(in crate::snap) fn held_bytes(&self) -> usize {
        let Ok(held) = self.held.lock() else { return 0 };
        held.iter().flatten().fold(0, |sum, c| sum.saturating_add(super::price(c.built.targets.report())))
    }
}

impl std::fmt::Debug for TargetsCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TargetsCache")
    }
}

/// What a target set that holds what `report` says takes in memory, in bytes (the prices above).
pub(in crate::snap) fn price(report: &cs::BuildReport) -> usize {
    let n = |v: u32| usize::try_from(v).unwrap_or(usize::MAX);
    let elements = usize::try_from(report.path_elements).unwrap_or(usize::MAX);
    n(report.objects)
        .saturating_mul(BYTES_PER_OBJECT)
        .saturating_add(n(report.points).saturating_mul(BYTES_PER_POINT))
        .saturating_add(n(report.lines).saturating_mul(BYTES_PER_LINE))
        .saturating_add(n(report.paths).saturating_mul(BYTES_PER_PATH))
        .saturating_add(elements.saturating_mul(BYTES_PER_PATH_ELEMENT))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/snap/adapter/targets_cache/probes.rs"]
mod probes;
