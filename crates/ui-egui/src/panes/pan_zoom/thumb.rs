//! The lines of the picture for one revision of the drawing.

use crate::edit::geom::P;
use crate::edit::scene::Scene;
use crate::work;

/// The most points one path of a shape keeps in the picture, the most paths a shape keeps, and the most points the whole picture holds.
pub(crate) const PATH_POINTS: usize = 32;
pub(crate) const PATHS_PER_SHAPE: usize = 8;
pub(crate) const POINT_BUDGET: usize = work::THUMB_POINT_BUDGET;
/// The points of a shape's box: what every shape has in the picture before any shape has detail.
const BOX_POINTS: usize = 5;

/// The lines of the picture for one revision of the drawing.
#[derive(Debug, Default)]
pub(crate) struct Thumb {
    /// The drawing's generation, the page, the revision of the scene it was made from and how many shapes the scene held.
    pub(super) key: (u64, u32, u64, usize),
    pub(super) lines: Vec<Line>,
    /// How many points the lines hold; how many shapes are drawn in less detail than they have (thinned, or only their box); and how many were left out
    /// because even their boxes did not fit the budget.
    pub points: usize,
    pub simplified: usize,
    pub left_out: usize,
}

/// One line of the picture: a shape's path, in inches of the page.
#[derive(Clone, Debug)]
pub(super) struct Line {
    pub(super) id: u32,
    pub(super) points: Vec<P>,
}

impl Thumb {
    /// Makes the lines of the picture from the scene, in the scene's order. **Every shape has a box first** ([`BOX_POINTS`] points): the budget holds the boxes
    /// of the shapes not yet drawn, and what is over that is shared equally among them as detail, a shape taking less than its share leaving more for the
    /// next. A shape with more detail than its share is drawn thinned (or, when the share is too small for its paths, as its box) and counted in
    /// `simplified`; shapes are left out only when even the boxes do not fit, and counted in `left_out`. The picture says both under it.
    pub(crate) fn build(scene: &Scene, generation: u64) -> Thumb {
        let n = scene.items.len();
        let mut lines = Vec::new();
        let (mut points, mut simplified, mut left_out) = (0usize, 0usize, 0usize);
        for (i, item) in scene.items.iter().enumerate() {
            let left = POINT_BUDGET.saturating_sub(points);
            if left < BOX_POINTS {
                left_out += 1;
                continue;
            }
            let remaining = n - i;
            let allowance = BOX_POINTS + left.saturating_sub(BOX_POINTS * remaining) / remaining;
            let paths: Vec<&Vec<P>> = item.painted_paths().filter(|p| p.len() >= 2).take(PATHS_PER_SHAPE).collect();
            let wanted: usize = paths.iter().map(|p| p.len().min(PATH_POINTS)).sum();
            let shown: Vec<Vec<P>> = if paths.is_empty() {
                vec![box_of(&item.corners)]
            } else if wanted <= allowance {
                paths.iter().map(|p| thin(p, PATH_POINTS)).collect()
            } else {
                let each = allowance / paths.len();
                if each >= 2 { paths.iter().map(|p| thin(p, each)).collect() } else { vec![box_of(&item.corners)] }
            };
            // Simplified: drawn with less than its whole outline, whatever cut it (the budget, the 32 points of a path, the 8 paths of a shape).
            let drawn: usize = shown.iter().map(Vec::len).sum();
            let whole: usize = item.painted_paths().filter(|p| p.len() >= 2).map(Vec::len).sum();
            if whole > 0 && drawn < whole {
                simplified += 1;
            }
            for line in shown {
                points += line.len();
                lines.push(Line { id: item.id, points: line });
            }
        }
        Thumb { key: (generation, scene.page, scene.revision, scene.items.len()), lines, points, simplified, left_out }
    }

    /// What the picture says under it when it is not the whole of the drawing, or nothing.
    pub(super) fn words(&self) -> Option<String> {
        let shapes = |n: usize| if n == 1 { "1 shape is".to_owned() } else { format!("{n} shapes are") };
        match (self.simplified, self.left_out) {
            (0, 0) => None,
            (s, 0) => Some(format!("{} drawn simplified.", shapes(s))),
            (0, l) => Some(format!("{} left out.", shapes(l))),
            (s, l) => Some(format!("{} drawn simplified and {l} left out.", shapes(s))),
        }
    }
}

/// The points of a path thinned to at most `max`, the first and the last kept.
fn thin(path: &[P], max: usize) -> Vec<P> {
    if path.len() <= max || max < 2 {
        return path.iter().take(max.max(1)).copied().collect();
    }
    let stride = (path.len() - 1).div_ceil(max - 1);
    let mut kept: Vec<P> = path.iter().step_by(stride).copied().collect();
    if let Some(last) = path.last()
        && kept.last() != Some(last)
    {
        if kept.len() >= max {
            kept.pop();
        }
        kept.push(*last);
    }
    kept
}

/// The box of a shape as a closed line: its four corners and the first again.
fn box_of(corners: &[P; 4]) -> Vec<P> {
    let mut line: Vec<P> = corners.to_vec();
    line.push(corners[0]);
    line
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/pan_zoom/thumb/tests.rs"]
mod tests;
