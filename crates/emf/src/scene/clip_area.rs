//! A clip in force: its path in twips, its rule and its box.

use kurbo::{BezPath, Rect, Shape as _};

/// A clip in force: its path in twips, its rule and its box.
pub(crate) struct ClipArea {
    pub(super) path: BezPath,
    pub(super) even_odd: bool,
    pub(super) bbox: Rect,
}

impl ClipArea {
    pub(crate) fn new(path: BezPath, even_odd: bool) -> ClipArea {
        let bbox = path.bounding_box();
        ClipArea { path, even_odd, bbox }
    }
}
