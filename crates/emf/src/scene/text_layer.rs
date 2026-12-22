//! A run of text as written, kept to be drawn again over a see-through fill, and what tells whether covers hide it.

use std::sync::Arc;

use craft_geom::FillRule;
use craft_pathops::BoolOp;
use kurbo::{BezPath, Point, Rect, Shape as _};

use crate::scene::{Budget, ClipArea, Layer, MIN_AREA, NotCut, area_of, contains, finite, overlap, rectangle};
use crate::text::Written;

pub(super) struct TextLayer {
    pub(super) written: Arc<Written>,
    pub(super) bbox: Rect,
    pub(super) clips: Vec<Arc<ClipArea>>,
    /// Each piece's band, its corners in twips.
    pub(super) bands: Vec<[Point; 4]>,
    /// How many covers were kept before the run: those after them are its covers.
    pub(super) first_cover: usize,
    /// How many covers had been kept when it was last found not covered: with no new one the answer is the same.
    pub(super) tested: usize,
    /// Covered, and so for good: no cover is ever taken away.
    pub(super) hidden: bool,
}

impl TextLayer {
    /// Whether the covers kept after the run was written hold every one of its bands, so that it cannot show (*Text a cover
    /// hides*). A run found covered stays hidden; one found not covered is tested again only once a cover has been kept since.
    pub(super) fn covered(&mut self, layers: &mut [Layer], covers: &[usize], budget: &mut Budget) -> bool {
        if self.tested >= covers.len() {
            return false;
        }
        self.tested = covers.len();
        let Some(over) = covers.get(self.first_cover..) else {
            return false;
        };
        self.hidden = self.bands.iter().all(|band| band_covered(band, layers, over, budget));
        self.hidden
    }
}

/// A run's band as a closed path of four straight sides.
fn band_path(band: &[Point; 4]) -> BezPath {
    let [a, b, c, d] = *band;
    let mut p = BezPath::new();
    p.move_to(a);
    p.line_to(b);
    p.line_to(c);
    p.line_to(d);
    p.close_path();
    p
}

/// Whether the covers `over` (indices into `layers`, bottom first) hold `band` together. They are taken from it from the top one down, by the
/// cut's difference, until less than [`MIN_AREA`] is left. Each cover looked at is a look, each difference a boolean of the picture's
/// budget. A cap spent or a refusal of the path library answers no: the run is then drawn again.
fn band_covered(band: &[Point; 4], layers: &mut [Layer], over: &[usize], budget: &mut Budget) -> bool {
    let mut left = band_path(band);
    let mut left_box = left.bounding_box();
    if !finite(left_box) {
        return false;
    }
    for &i in over.iter().rev() {
        if !budget.visit() {
            return false;
        }
        let Some(layer) = layers.get_mut(i) else {
            return false;
        };
        if !overlap(layer.bbox, left_box) {
            continue;
        }
        let (area, area_rule) = match layer.area(budget) {
            Ok(Some(area)) => area,
            Ok(None) => continue,
            Err(NotCut) => return false,
        };
        // A rectangle that holds all that is left takes it whole, with no boolean.
        if rectangle(area).is_some_and(|r| contains(r, left_box)) {
            return true;
        }
        let Ok(rest) = budget.op(&left, FillRule::NonZero, area, area_rule, BoolOp::Difference) else {
            return false;
        };
        if area_of(&rest) < MIN_AREA {
            return true;
        }
        left_box = rest.bounding_box();
        left = rest;
    }
    false
}
