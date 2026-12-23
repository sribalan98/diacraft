//! Seams of the file reader that the tests reach: the caps a write is held to and how many files a save has made in memory in the calling thread.

use super::{DRAWIO_CAPS, FileLimits, SAVES_MADE, SCENE_LIMITS};

/// How many files a save, or `file.check_compatibility`, has made in memory in the calling thread. The writer runs once for each, and the save does not make its file twice.
#[must_use]
pub fn saves_made() -> u64 {
    SAVES_MADE.with(std::cell::Cell::get)
}

/// Runs `work` with the draw.io writer held to `caps` in the calling thread, so that a test sees a save or an export refused by a cap (W-R12) without a drawing that passes
/// the writer's own. Test support: `#[doc(hidden)]`, and nothing in the engine calls it.
#[doc(hidden)]
pub fn with_drawio_caps<T>(caps: FileLimits, work: impl FnOnce() -> T) -> T {
    let before = DRAWIO_CAPS.with(|held| held.replace(Some(caps)));
    let out = work();
    DRAWIO_CAPS.with(|held| held.set(before));
    out
}

/// Runs `work` with the scene writer held to `limits` in the calling thread, as `with_drawio_caps` holds the draw.io writer. Nothing in the engine calls it.
pub fn with_scene_limits<T>(limits: diacraft_scenejson::Limits, work: impl FnOnce() -> T) -> T {
    let before = SCENE_LIMITS.with(|held| held.replace(Some(limits)));
    let out = work();
    SCENE_LIMITS.with(|held| held.replace(before));
    out
}
