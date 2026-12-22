//! The silhouette of a shape: regions in paper inches, each with whether it is filled by the odd-crossings rule (else by the winding rule).

use craft_geom::{FillRule, PathData};
use craft_pathops::{Join as OpsJoin, try_offset_path, try_unite_all_with, with_limits};
use kurbo::{Affine, BezPath, Cap, Join, Rect, Stroke, StrokeOpts};

use crate::cells::style::LineLook;
use crate::painting::line::dash;
use crate::painting::line::ends::Ends;
use crate::painting::line::points::without_points;
use crate::painting::target::{Paint, Target};

use super::outline_limits;

/// How much bigger than paper a silhouette is when its outline is shrunk: `craft_pathops` refits to 0.01 of its units, which at this scale is a
/// hundred-thousandth of an inch (the scale the engine's Offset works at, `draw/shapeops/offset.rs`).
const SCALE: f64 = 1_000.0;

/// The mitre limit the shrinking is asked for. Its joins are round, so no mitre is made.
const MITRE_LIMIT: f64 = 4.0;

/// The silhouette of a shape: regions in paper inches, each with whether it is filled by the odd-crossings rule (else by the winding
/// rule). The silhouette is their union.
#[derive(Default)]
pub(crate) struct Silhouette {
    pub(super) regions: Vec<(BezPath, bool)>,
}

impl Silhouette {
    pub(crate) fn add_fill(&mut self, path: BezPath, even_odd: bool) {
        if !path.is_empty() {
            self.regions.push((path, even_odd));
        }
    }

    /// The region `pen` covers along `path`, to within `tolerance`.
    pub(crate) fn add_stroke(&mut self, path: &BezPath, pen: &Stroke, tolerance: f64) {
        if path.is_empty() || !(pen.width > 0.0 && pen.width.is_finite()) {
            return;
        }
        self.add_fill(kurbo::stroke(without_points(path).iter(), pen, &StrokeOpts::default(), tolerance), false);
    }

    /// The line of a shape: its shaft as a solid stroke whatever its dashes, and the marks of its ends. The inside of a hollow mark
    /// counts when the shape has a fill, which is what is painted there.
    pub(crate) fn add_line(&mut self, line: &LineLook, drawn: (&BezPath, Option<&Ends>), widths: dash::Widths, filled: bool, px_per_inch: f64) {
        let (paper, ends) = drawn;
        let tolerance = 0.1 / px_per_inch;
        let pen = dash::plan(widths, 1, line.cap, 0.0, px_per_inch).stroke;
        self.add_stroke(ends.map_or(paper, |e| &e.shaft), &pen, tolerance);
        let Some(ends) = ends else { return };
        self.add_fill(ends.fill.clone(), false);
        self.add_fill(ends.fill_even_odd.clone(), true);
        if filled {
            for region in &ends.hollow {
                self.add_fill(region.clone(), false);
            }
        }
        let mark = Stroke::new(widths.drawn).with_caps(Cap::Round).with_join(Join::Round);
        self.add_stroke(&ends.strokes, &mark, tolerance);
        for part in &ends.parts {
            self.add_fill(part.fill.clone(), true);
            let width = if part.width > 0.0 { part.width } else { widths.drawn };
            let (cap, join) = dash::cap_and_join(part.cap);
            self.add_stroke(&part.stroke, &Stroke::new(width).with_caps(cap).with_join(join).with_miter_limit(dash::MITRE_LIMIT), tolerance);
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.regions.is_empty()
    }

    /// The silhouette taken through `by`, from paper inches to paper inches.
    pub(crate) fn moved(&self, by: Affine) -> Silhouette {
        Silhouette { regions: self.regions.iter().map(|(path, even_odd)| (by * path.clone(), *even_odd)).collect() }
    }

    pub(crate) fn elements(&self) -> usize {
        self.regions.iter().map(|(p, _)| p.elements().len()).fold(0, usize::saturating_add)
    }

    /// The box that holds every region.
    pub(super) fn bounds(&self) -> Option<Rect> {
        self.regions.iter().map(|(p, _)| p.control_box()).reduce(|a, b| a.union(b))
    }

    /// Paints the silhouette in `paint`, grown by `grow / 2` on every side: each region filled, and for a `grow` above 0 stroked that wide with
    /// round joins and caps.
    pub(super) fn paint<T: Target>(&self, target: &mut T, paint: &Paint, grow: f64) {
        for (region, even_odd) in &self.regions {
            target.fill(region, paint, *even_odd);
            if grow > 0.0 {
                target.stroke(region, &Stroke::new(grow).with_caps(Cap::Round).with_join(Join::Round), paint);
            }
        }
    }

    /// The silhouette as one path, to be filled by the winding rule. `None` if the library will not do it within its limits.
    pub(crate) fn united(&self) -> Option<BezPath> {
        let (to_work, parts) = self.to_work()?;
        let parts: Vec<(&PathData, FillRule)> = parts.iter().map(|(p, rule)| (p, *rule)).collect();
        with_limits(outline_limits(), || try_unite_all_with(&parts, 0.01)).ok().map(|path| to_work.inverse() * path.to_bezpath())
    }

    /// The regions as `craft_pathops` takes them, and the map there from paper inches.
    fn to_work(&self) -> Option<(Affine, Vec<(PathData, FillRule)>)> {
        let centre = self.bounds()?.center();
        let to_work = Affine::scale(SCALE) * Affine::translate(-centre.to_vec2());
        let moved = self
            .regions
            .iter()
            .map(|(p, even_odd)| (PathData::from_bezpath(&(to_work * p.clone())), if *even_odd { FillRule::EvenOdd } else { FillRule::NonZero }))
            .collect();
        Some((to_work, moved))
    }

    /// The silhouette shrunk inward by `by` paper inches (the inward offset `craft_pathops` makes), to be filled by the winding rule. A
    /// part narrower than twice `by` is gone, so the answer may be empty. `None` if the library will not do it within its limits.
    pub(super) fn shrunk(&self, by: f64) -> Option<BezPath> {
        let (to_work, moved) = self.to_work()?;
        let parts: Vec<(&PathData, FillRule)> = moved.iter().map(|(p, rule)| (p, *rule)).collect();
        let shrunk = with_limits(outline_limits(), || {
            let one = try_unite_all_with(&parts, 0.01)?;
            try_offset_path(&one, -by * SCALE, OpsJoin::Round, MITRE_LIMIT)
        });
        shrunk.ok().map(|path| to_work.inverse() * path.to_bezpath())
    }
}
