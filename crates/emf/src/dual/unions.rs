//! The unions that make a non-zero fill the same under both fill rules and a line's outline free of overlaps, within their one budget ([`MAX_UNIONS`], [`MAX_UNION_WORK`], [`MAX_UNION_ELEMENTS`]).

use craft_geom::{FillRule, PathData};
use craft_pathops::{try_unite_all_with, with_limits};
use kurbo::BezPath;

use crate::limits::{MAX_UNION_ELEMENTS, MAX_UNION_WORK, MAX_UNIONS};

/// The unions that make a non-zero fill the same under both fill rules and a line's outline free of overlaps, within
/// their one budget ([`MAX_UNIONS`], [`MAX_UNION_WORK`], [`MAX_UNION_ELEMENTS`]). The writer holds it, Dual or not.
#[derive(Default)]
pub(crate) struct Unions {
    count: u32,
    work: u64,
}

impl Unions {
    /// The union of `twips` alone under the non-zero rule: simple figures, outsides wound one way and holes the other, so that odd crossings
    /// fill the same; refitted within a tenth of a twip. `None` past the budget or when the path library refuses.
    pub(crate) fn unite(&mut self, twips: &BezPath) -> Option<BezPath> {
        let n = twips.elements().len();
        if self.count >= MAX_UNIONS || n > MAX_UNION_ELEMENTS || self.work.saturating_add(n as u64) > MAX_UNION_WORK {
            return None;
        }
        self.count += 1;
        self.work = self.work.saturating_add(n as u64);
        let path = PathData::from_bezpath(twips);
        with_limits(crate::scene::path_limits(), || try_unite_all_with(&[(&path, FillRule::NonZero)], crate::scene::PRECISION))
            .ok()
            .map(|united| united.to_bezpath())
    }
}
