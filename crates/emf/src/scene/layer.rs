//! A drawn item a see-through fill may cover: the area it paints, what lies under it, its clips and its bounds.

use std::sync::Arc;

use craft_geom::FillRule;
use craft_pathops::BoolOp;
use diacraft_render::for_stroker;
use kurbo::{BezPath, Rect, Shape as _, StrokeOpts};

use crate::limits::MAX_CUT_ELEMENTS;
use crate::scene::{Area, Budget, ClipArea, MIN_AREA, NotCut, Shape, Under, area_of, outline_tolerance, rule};

/// The most elements a line's outline may be guessed to have before it is made: more, and the fill over it is its stopgap.
const OUTLINE_GUESS_PER_ELEMENT: usize = 8;

pub(super) struct Layer {
    pub(super) area: Area,
    pub(super) under: Under,
    pub(super) clips: Vec<Arc<ClipArea>>,
    pub(super) bbox: Rect,
}

impl Layer {
    /// The area the layer covers, made the first time it is asked (a line's outline, then its clips laid on it), or `None` when it covers
    /// nothing.
    pub(super) fn area(&mut self, budget: &mut Budget) -> Result<Option<(&BezPath, FillRule)>, NotCut> {
        if let Area::NotYet(_) = &self.area {
            let Area::NotYet(shape) = std::mem::replace(&mut self.area, Area::Failed) else {
                return Err(NotCut);
            };
            self.area = Layer::make(shape, &self.clips, budget)?;
        }
        match &self.area {
            Area::Made(p, r) => Ok(Some((p, *r))),
            Area::Failed => Err(NotCut),
            _ => Ok(None),
        }
    }

    #[expect(clippy::cast_precision_loss, reason = "the outline element and cut caps are far below 2^53")]
    fn make(shape: Shape, clips: &[Arc<ClipArea>], budget: &mut Budget) -> Result<Area, NotCut> {
        let (mut path, mut fill_rule) = match shape {
            Shape::Fill(p, even_odd) => (p, rule(even_odd)),
            Shape::Line(p, stroke) => {
                let guess = p.elements().len() as f64 * OUTLINE_GUESS_PER_ELEMENT as f64;
                if guess > MAX_CUT_ELEMENTS as f64 {
                    return Err(NotCut);
                }
                let b = p.bounding_box();
                let tolerance = outline_tolerance(b.width().max(b.height()) + stroke.width).ok_or(NotCut)?;
                let (p, stroke) = for_stroker(&p, &stroke);
                (kurbo::stroke(p.iter(), &stroke, &StrokeOpts::default(), tolerance), FillRule::NonZero)
            }
        };
        for clip in clips {
            path = budget.op(&path, fill_rule, &clip.path, rule(clip.even_odd), BoolOp::Intersect)?;
            fill_rule = FillRule::NonZero;
            if area_of(&path) < MIN_AREA {
                return Ok(Area::Nothing);
            }
        }
        if path.elements().is_empty() {
            return Ok(Area::Nothing);
        }
        Ok(Area::Made(path, fill_rule))
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/emf/src/scene/layer/tests.rs"]
mod tests;
